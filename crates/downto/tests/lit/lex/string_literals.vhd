-- RUN: downto lex %s | FileCheck %s
-- Doubled quotes, comment markers and Latin-1 text inside strings.
assert ready report "say ""hi"" -- not a comment" severity note;
constant empty : string := "";
constant quote : string := """";
constant latin : string := "Größe ÿ";
constant pct : string := %50%% done%;
-- CHECK: Report report
-- CHECK-NEXT: Whitespace
-- CHECK-NEXT: StringLiteral "say ""hi"" -- not a comment"
-- CHECK-NEXT: Whitespace
-- CHECK-NEXT: Severity severity
-- CHECK: StringLiteral ""
-- CHECK-NEXT: Semicolon ;
-- CHECK: StringLiteral """"
-- CHECK-NEXT: Semicolon ;
-- CHECK: StringLiteral "Größe ÿ"
-- CHECK: StringLiteral %50%% done%
-- CHECK-NEXT: Semicolon ;
