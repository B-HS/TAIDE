var NAME = "file:///main.ts";
var TEXT1 = "const xs = [1, 2, 3];\nxs.ma";
var TEXT2 = "const xs = [1, 2, 3];\nfunction total(values: number[]) { return values.reduce((a, b) => a + b, 0); }\nclass Counter { count = 0; increment() { this.count += 1; } }\nnew Counter().inc";
var files = {};
files[NAME] = { text: TEXT1, version: 1 };
var options = { allowNonTsExtensions: true, target: ts.ScriptTarget.ESNext };
var libraryName = function (name) { return name.replace(/^.*\//, ""); };
var host = {
    getCompilationSettings: function () { return options; },
    getScriptFileNames: function () { return Object.keys(files); },
    getScriptVersion: function (name) { return files[name] ? String(files[name].version) : "1"; },
    getScriptSnapshot: function (name) {
        var content = files[name] ? files[name].text : libFileMap[libraryName(name)];
        return content === undefined ? undefined : ts.ScriptSnapshot.fromString(content);
    },
    getCurrentDirectory: function () { return ""; },
    getDefaultLibFileName: function (settings) { return ts.getDefaultLibFileName(settings); },
    fileExists: function (name) { return !!files[name] || libFileMap[libraryName(name)] !== undefined; },
    readFile: function (name) { return files[name] ? files[name].text : libFileMap[libraryName(name)]; },
};
var service = ts.createLanguageService(host);
var completions = function (offset) {
    var result = service.getCompletionsAtPosition(NAME, offset, undefined);
    return result ? result.entries.filter(function (entry) { return /^(ma|inc)/.test(entry.name); }).map(function (entry) { return entry.name; }) : null;
};
var quickInfo = function (offset) {
    var info = service.getQuickInfoAtPosition(NAME, offset);
    return info ? ts.displayPartsToString(info.displayParts) : null;
};
var edit = function () { files[NAME] = { text: TEXT2, version: 2 }; };
ts.version;
