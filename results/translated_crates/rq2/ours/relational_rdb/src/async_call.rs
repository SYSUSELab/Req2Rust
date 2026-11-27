// AsyncCall framework for separating input validation errors from execution errors.

use crate::error::{Result, Error, OH_Rdb_ErrCode};

/// Holds an optional Error set during input validation.
pub struct ContextBase {
    error: Option<Error>,
}

impl ContextBase {
    pub fn new() -> Self {
        ContextBase { error: None }
    }

    pub fn set_error(&mut self, err: Error) {
        self.error = Some(err);
    }

    pub fn take_error(&mut self) -> Option<Error> {
        self.error.take()
    }
}

/// An asynchronous call that separates input, execute, and output phases.
///
/// Usage:
/// ```ignore
/// let mut ctx = ContextBase::new();
/// let result = AsyncCall::run(
///     &mut ctx,
///     |ctx| {
///         // validate input; set error on ctx if invalid
///     },
///     |ctx| {
///         // perform the actual operation; return native error code (0 on success)
///     },
///     |ctx| {
///         // process output on success
///     },
/// );
/// ```
pub struct AsyncCall;

impl AsyncCall {
    pub fn run<I, E, O>(
        ctx: &mut ContextBase,
        input: I,
        execute: E,
        output: O,
    ) -> Result<()>
    where
        I: FnOnce(&mut ContextBase),
        E: FnOnce(&ContextBase) -> i32,
        O: FnOnce(&ContextBase),
    {
        input(ctx);

        if let Some(err) = ctx.take_error() {
            return Err(err);
        }

        let native_code = execute(ctx);

        if native_code != 0 {
            // Convert native error code to Error using the error module's mapping.
            let err = Error::from_native_code_simple(native_code);
            ctx.set_error(err.clone());
            return Err(err);
        }

        output(ctx);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::OH_Rdb_ErrCode;

    #[test]
    fn test_input_error_stops_execute_and_output() {
        let mut ctx = ContextBase::new();

        let input = |ctx: &mut ContextBase| {
            ctx.set_error(Error::param_error("input error"));
        };

        let execute = |_ctx: &ContextBase| -> i32 {
            panic!("execute should not be called");
        };

        let output = |_ctx: &ContextBase| {
            panic!("output should not be called");
        };

        let result = AsyncCall::run(&mut ctx, input, execute, output);

        assert!(result.is_err());
        let err = result.unwrap_err();
        assert_eq!(err.code, OH_Rdb_ErrCode::InvalidArgs);
        assert_eq!(err.message, "input error");
    }

    #[test]
    fn test_execute_error_skips_output_and_returns_business_error() {
        let mut ctx = ContextBase::new();

        let input = |_ctx: &mut ContextBase| {};

        // Return a native error code that the mapping table will convert.
        let execute = |_ctx: &ContextBase| -> i32 {
            14800014 // E_ALREADY_CLOSED
        };

        let output = |_ctx: &ContextBase| {
            panic!("output should not be called");
        };

        let result = AsyncCall::run(&mut ctx, input, execute, output);

        assert!(result.is_err());
        let err = result.unwrap_err();
        // Check that the error has the correct code and message.
        assert_eq!(err.code, OH_Rdb_ErrCode::AlreadyClosed);
        assert_eq!(err.message, "The RdbStore or ResultSet is already closed.");
    }

    #[test]
    fn test_success_calls_output() {
        let mut ctx = ContextBase::new();
        let mut output_called = false;

        let input = |_ctx: &mut ContextBase| {};
        let execute = |_ctx: &ContextBase| -> i32 { 0 };
        let output = |_ctx: &ContextBase| {
            output_called = true;
        };

        let result = AsyncCall::run(&mut ctx, input, execute, output);

        assert!(result.is_ok());
        assert!(output_called);
    }
}
