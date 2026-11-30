use std::ffi::{CString, c_char, c_void};
use std::time::Instant;

#[link(name = "JavaScriptCore", kind = "framework")]
unsafe extern "C" {
    fn JSGlobalContextCreate(class: *mut c_void) -> *mut c_void;
    fn JSGlobalContextRelease(context: *mut c_void);
    fn JSStringCreateWithUTF8CString(text: *const c_char) -> *mut c_void;
    fn JSStringRelease(text: *mut c_void);
    fn JSEvaluateScript(
        context: *mut c_void,
        script: *mut c_void,
        this: *mut c_void,
        url: *mut c_void,
        line: i32,
        exception: *mut *mut c_void,
    ) -> *mut c_void;
    fn JSValueToStringCopy(
        context: *mut c_void,
        value: *mut c_void,
        exception: *mut *mut c_void,
    ) -> *mut c_void;
    fn JSStringGetMaximumUTF8CStringSize(text: *mut c_void) -> usize;
    fn JSStringGetUTF8CString(text: *mut c_void, buffer: *mut c_char, size: usize) -> usize;
}

fn text(context: *mut c_void, value: *mut c_void) -> String {
    unsafe {
        let copied = JSValueToStringCopy(context, value, std::ptr::null_mut());
        let size = JSStringGetMaximumUTF8CStringSize(copied);
        let mut buffer = vec![0u8; size];
        let written = JSStringGetUTF8CString(copied, buffer.as_mut_ptr().cast(), size);
        JSStringRelease(copied);
        buffer.truncate(written.saturating_sub(1));
        String::from_utf8_lossy(&buffer).into_owned()
    }
}

fn evaluate(context: *mut c_void, source: &str) -> Result<String, String> {
    let source = CString::new(source).unwrap();
    unsafe {
        let script = JSStringCreateWithUTF8CString(source.as_ptr());
        let mut exception = std::ptr::null_mut();
        let value = JSEvaluateScript(
            context,
            script,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            1,
            &mut exception,
        );
        JSStringRelease(script);
        if value.is_null() {
            return Err(text(context, exception));
        }
        Ok(text(context, value))
    }
}

fn main() {
    let directory = std::env::args().nth(1).unwrap();
    let services = std::fs::read_to_string(format!("{directory}/typescriptServices.js")).unwrap();
    let services = services.rsplit_once("\nexport {").unwrap().0.to_owned();
    let libraries = std::fs::read_to_string(format!("{directory}/lib.js")).unwrap();
    let libraries = libraries
        .rsplit_once("\nexport {")
        .unwrap()
        .0
        .replacen("const libFileMap", "var libFileMap", 1);
    let harness = std::fs::read_to_string(std::env::args().nth(2).unwrap()).unwrap();
    let started = Instant::now();
    let context = unsafe { JSGlobalContextCreate(std::ptr::null_mut()) };
    println!("context {:?}", started.elapsed());
    for (label, source) in [("services", &services), ("lib", &libraries), ("harness", &harness)] {
        let step = Instant::now();
        let result = evaluate(context, source);
        println!("{label} {:?} {:?}", step.elapsed(), result.map(|value| value.chars().take(80).collect::<String>()));
    }
    for (label, source) in [
        ("completion-1", "JSON.stringify(completions('xs.ma'.length + 20))"),
        ("completion-2", "JSON.stringify(completions('xs.ma'.length + 20))"),
        ("quick-info", "JSON.stringify(quickInfo(6))"),
        ("syntactic", "JSON.stringify(service.getSyntacticDiagnostics(NAME).length)"),
        ("edit+completion", "edit(); JSON.stringify(completions(TEXT2.length))"),
        ("outline", "JSON.stringify(service.getNavigationTree(NAME).childItems.map(function (item) { return item.text; }))"),
        ("format", "JSON.stringify(service.getFormattingEditsForDocument(NAME, { tabSize: 4, insertSpaces: true }).length)"),
    ] {
        let step = Instant::now();
        let result = evaluate(context, source);
        println!("{label} {:?} {:?}", step.elapsed(), result.map(|value| value.chars().take(160).collect::<String>()));
    }
    println!("total {:?}", started.elapsed());
    unsafe { JSGlobalContextRelease(context) };
}
