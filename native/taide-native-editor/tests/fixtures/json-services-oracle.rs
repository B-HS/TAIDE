const ORACLE_SCHEMA_URI: &str = "http://example.com/oracle.json";
const ORACLE_SCHEMA: &str = "{\"type\":\"object\",\"properties\":{\"tuple\":{\"type\":\"array\",\"items\":[{\"enum\":[\"left\",\"right\"],\"enumDescriptions\":[\"L\",\"R\"]},{\"type\":\"boolean\",\"description\":\"second slot\"}]},\"snippet\":{\"type\":\"object\",\"defaultSnippets\":[{\"label\":\"deep\",\"description\":\"nested body\",\"body\":{\"a\":[1,{\"b\":[\"$1\",true]}]}},{\"label\":\"text\",\"markdownDescription\":\"*text* body\",\"bodyText\":\"{\\n\\\"x\\\": ${1:2}\\n}\"}]},\"names\":{\"type\":\"object\",\"propertyNames\":{\"enum\":[\"alpha\",\"beta\"],\"enumDescriptions\":[\"first name\",\"second name\"]}},\"marked\":{\"type\":\"object\",\"propertyNames\":{\"enum\":[\"gamma\"],\"markdownEnumDescriptions\":[\"**third** name\"]}},\"mapped\":{\"type\":\"object\",\"patternProperties\":{\"^x-\":{\"type\":\"string\",\"enum\":[\"on\",\"off\"],\"description\":\"extension value\"}}},\"md\":{\"markdownDescription\":\"**bold** text\",\"markdownEnumDescriptions\":[\"*A*\",\"*B*\"],\"enum\":[1,2]},\"matrix\":{\"type\":\"array\",\"items\":{\"type\":\"array\",\"items\":{\"enum\":[\"m\"]}}}}}";
const COMPLETION_CASES: &[(&str, usize, bool, &str)] = &[
    ("{\"$schema\":\"http://example.com/oracle.json\",}", 44, false, "tuple\tProperty\t\"tuple\": [$1]\t\"tuple\"\t-\tP:\t-\t-\t44..44\nsnippet\tProperty\t\"snippet\": $1\t\"snippet\"\t-\tP:\t-\teditor.action.triggerSuggest\t44..44\nnames\tProperty\t\"names\": {$1}\t\"names\"\t-\tP:\t-\t-\t44..44\nmarked\tProperty\t\"marked\": {$1}\t\"marked\"\t-\tP:\t-\t-\t44..44\nmapped\tProperty\t\"mapped\": {$1}\t\"mapped\"\t-\tP:\t-\t-\t44..44\nmd\tProperty\t\"md\": $1\t\"md\"\t-\tM:**bold** text\t-\teditor.action.triggerSuggest\t44..44\nmatrix\tProperty\t\"matrix\": [$1]\t\"matrix\"\t-\tP:\t-\t-\t44..44"),
    ("{\"$schema\":\"http://example.com/oracle.json\",\"tuple\":[]}", 53, false, "\"left\"\tValue\t\"left\"\t-\t-\tP:L\t-\t-\t53..53\n\"right\"\tValue\t\"right\"\t-\t-\tP:R\t-\t-\t53..53"),
    ("{\"$schema\":\"http://example.com/oracle.json\",\"tuple\":[\"left\",]}", 60, false, "true\tValue\ttrue\t-\t-\tP:\t-\t-\t60..60\nfalse\tValue\tfalse\t-\t-\tP:\t-\t-\t60..60"),
    ("{\"$schema\":\"http://example.com/oracle.json\",\"snippet\":}", 54, false, "deep\tModule\t{\n\t\"a\": [\n\t\t1,\n\t\t{\n\t\t\t\"b\": [\n\t\t\t\t\"$1\",\n\t\t\t\ttrue\n\t\t\t]\n\t\t}\n\t]\n}\t{\"a\":[1,{\"b\":[\"\",true]}]}\t-\tP:nested body\t-\t-\t54..54\ntext\tModule\t{\n\"x\": ${1:2}\n}\t{\"x\": ${1:2}}\t-\tM:*text* body\t-\t-\t54..54"),
    ("{\"$schema\":\"http://example.com/oracle.json\",\"names\":{}}", 53, false, "alpha\tProperty\t\"alpha\": $1\t\"alpha\"\t-\tP:first name\t-\teditor.action.triggerSuggest\t53..53\nbeta\tProperty\t\"beta\": $1\t\"beta\"\t-\tP:second name\t-\teditor.action.triggerSuggest\t53..53"),
    ("{\"$schema\":\"http://example.com/oracle.json\",\"marked\":{\"\"}}", 55, false, "gamma\tProperty\t\"gamma\": $1\t\"gamma\"\t-\tM:**third** name\t-\teditor.action.triggerSuggest\t54..56"),
    ("{\"$schema\":\"http://example.com/oracle.json\",\"mapped\":{\"x-a\":}}", 60, false, "\"on\"\tValue\t\"on\"\t-\t-\tP:extension value\t-\t-\t60..60\n\"off\"\tValue\t\"off\"\t-\t-\tP:extension value\t-\t-\t60..60"),
    ("{\"$schema\":\"http://example.com/oracle.json\",\"mapped\":{\"y-a\":}}", 60, false, ""),
    ("{\"$schema\":\"http://example.com/oracle.json\",\"md\":}", 49, false, "1\tValue\t1\t-\t-\tM:*A*\t-\t-\t49..49\n2\tValue\t2\t-\t-\tM:*B*\t-\t-\t49..49"),
    ("{\"$schema\":\"http://example.com/oracle.json\",\"matrix\":}", 53, false, "[]\tValue\t[$1]\t-\t-\tP:\tNew array\t-\t53..53"),
    ("{\"$schema\":\"http://example.com/oracle.json\",\"matrix\":[]}", 54, false, "[]\tValue\t[$1]\t-\t-\tP:\tNew array\t-\t54..54"),
];
const HOVER_CASES: &[(&str, usize, &str)] = &[
    ("{\"$schema\":\"http://example.com/oracle.json\",\"mapped\":{\"x-a\":\"on\"}}", 56, "54..59\textension value"),
    ("{\"$schema\":\"http://example.com/oracle.json\",\"mapped\":{\"x-a\":\"on\"}}", 62, "60..64\textension value"),
    ("{\"$schema\":\"http://example.com/oracle.json\",\"tuple\":[\"left\",true]}", 56, "-"),
    ("{\"$schema\":\"http://example.com/oracle.json\",\"tuple\":[\"left\",true]}", 62, "-"),
    ("{\"$schema\":\"http://example.com/oracle.json\",\"md\":1}", 46, "44..48\t**bold** text\n\n`1`: *A*"),
    ("{\"$schema\":\"http://example.com/oracle.json\",\"md\":2}", 49, "49..50\t**bold** text\n\n`2`: *B*"),
    ("{\"$schema\":\"http://example.com/oracle.json\",\"names\":{\"alpha\":1}}", 56, "-"),
    ("{\"$schema\":\"http://example.com/oracle.json\",\"matrix\":[[\"m\"]]}", 56, "-"),
];
