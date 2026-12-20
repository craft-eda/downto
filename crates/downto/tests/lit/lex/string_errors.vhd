-- RUN: not downto lex %s 2>&1 | FileCheck %s
-- An unterminated string ends at the line end; lexing resumes on the next line.
report "missing quote;
entity after_error is end;
report "tab	inside";
report "snow ☃";
-- CHECK: Report report
-- CHECK-NEXT: Whitespace
-- CHECK-NEXT: StringLiteral "missing quote;
-- CHECK-NEXT: Whitespace
-- CHECK-NEXT: Entity entity
-- CHECK-NEXT: Whitespace
-- CHECK-NEXT: Identifier after_error
-- CHECK: StringLiteral "tab\tinside"
-- CHECK: StringLiteral "snow ☃"
-- CHECK: error[DT0005]: unterminated string literal
-- CHECK: error[DT0008]: literal contains a character that is not graphic
-- CHECK: error[DT0008]: literal contains a character that is not graphic
-- CHECK-NOT: error
