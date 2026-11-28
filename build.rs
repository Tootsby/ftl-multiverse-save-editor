fn main() {
    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set("ProductName", "FTL: Multiverse Save Editor");
        res.set(
            "FileDescription",
            "Save Editor and Quest Unlocker for FTL: Multiverse",
        );
        res.set("OriginalFilename", "FTLMultiverseSaveEditor.exe");
        res.set("InternalName", "FTLMultiverseSaveEditor");
        res.set("LegalCopyright", "MIT License");
        res.set_manifest(
            r#"<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3">
    <security>
      <requestedPrivileges>
        <requestedExecutionLevel level="asInvoker" uiAccess="false" />
      </requestedPrivileges>
    </security>
  </trustInfo>
  <compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1">
    <application>
      <supportedOS Id="{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}" />
    </application>
  </compatibility>
</assembly>"#,
        );
        if let Err(err) = res.compile() {
            println!("cargo:warning=winresource skipped: {}", err);
        }
    }
}
