use crate::analytics_util::HaMetaMessage;
use crate::error::{AnsError, AnsResult};

/// Status helper for tracking operation status with scene/branch info
/// Matching OHOS Notification::AnsStatus
#[derive(Debug, Clone)]
pub struct AnsStatus {
    err_code: i32,
    msg: String,
    scene_id: i32,
    branch_id: i32,
    path: String,
}

impl AnsStatus {
    pub fn new(err_code: i32, msg: &str) -> Self {
        AnsStatus {
            err_code,
            msg: msg.to_string(),
            scene_id: -1,
            branch_id: -1,
            path: String::new(),
        }
    }

    pub fn with_scene_branch(err_code: i32, msg: &str, scene_id: i32, branch_id: i32) -> Self {
        AnsStatus {
            err_code,
            msg: msg.to_string(),
            scene_id,
            branch_id,
            path: String::new(),
        }
    }

    pub fn ok() -> Self {
        AnsStatus {
            err_code: 0,
            msg: String::new(),
            scene_id: -1,
            branch_id: -1,
            path: String::new(),
        }
    }

    pub fn is_ok(&self) -> bool {
        self.err_code == 0
    }

    pub fn get_err_code(&self) -> i32 {
        self.err_code
    }

    pub fn append_scene_branch(&mut self, scene_id: i32, branch_id: i32) -> &mut Self {
        self.scene_id = scene_id;
        self.branch_id = branch_id;
        self
    }

    pub fn append_scene_branch_with_msg(
        &mut self,
        scene_id: i32,
        branch_id: i32,
        msg: &str,
    ) -> &mut Self {
        self.scene_id = scene_id;
        self.branch_id = branch_id;
        self.msg = msg.to_string();
        self
    }

    pub fn invalid_param(scene_id: i32, branch_id: i32) -> Self {
        AnsStatus::with_scene_branch(
            crate::error::ERR_ANS_INVALID_PARAM,
            "invalid parameter",
            scene_id,
            branch_id,
        )
    }

    pub fn invalid_param_with_msg(msg: &str, scene_id: i32, branch_id: i32) -> Self {
        AnsStatus::with_scene_branch(crate::error::ERR_ANS_INVALID_PARAM, msg, scene_id, branch_id)
    }

    pub fn build_message(&self, is_print: bool) -> HaMetaMessage {
        let message = HaMetaMessage {
            scene_id: crate::analytics_util::EventSceneId::from_i32(self.scene_id),
            branch_id: crate::analytics_util::EventBranchId::from_i32(self.branch_id),
            error_code: self.err_code,
            msg: if self.msg.is_empty() { String::new() } else { self.msg.clone() },
        };
        if is_print {
            log::info!(
                "AnsStatus: path={}, errCode={}, sceneId={}, branchId={}, msg={}",
                self.path,
                self.err_code,
                self.scene_id,
                self.branch_id,
                self.msg
            );
        }
        message
    }

    fn format_scene_branch_str(&self) -> String {
        format!("scene_{}_branch_{}", self.scene_id, self.branch_id)
    }

    /// Convert to AnsError
    pub fn to_error(&self) -> AnsError {
        AnsError::from_err_code(self.err_code)
    }

    /// Convert to Result
    pub fn to_result(&self) -> AnsResult<()> {
        if self.is_ok() {
            Ok(())
        } else {
            Err(self.to_error())
        }
    }
}

impl From<i32> for AnsStatus {
    fn from(code: i32) -> Self {
        AnsStatus::new(code, "")
    }
}

impl From<(i32, &str)> for AnsStatus {
    fn from((code, msg): (i32, &str)) -> Self {
        AnsStatus::new(code, msg)
    }
}

impl From<AnsError> for AnsStatus {
    fn from(err: AnsError) -> Self {
        AnsStatus::new(err.to_err_code(), &err.to_string())
    }
}
