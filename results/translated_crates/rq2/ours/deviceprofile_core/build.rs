fn main() {
    #[cfg(feature = "ohos")]
    {
        println!("cargo:rustc-link-lib=ohos_adapter");
        println!("cargo:rustc-cfg=ohos_kv_real");
    }
}
