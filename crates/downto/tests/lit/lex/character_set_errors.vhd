-- RUN: not downto lex %s 2>&1 | FileCheck %s
-- Characters outside ISO 8859-1 and stray graphic characters are invalid tokens.
signal s☃ : bit;
signal t : bit := $1;
signal u : bit;~
entity still_lexed is end;
-- CHECK: Identifier s
-- CHECK-NEXT: Invalid ☃
-- CHECK: Invalid $
-- CHECK-NEXT: DecimalLiteral 1
-- CHECK: Invalid ~
-- CHECK: Identifier still_lexed
-- CHECK: input.vhd:{{[0-9]+}}..{{[0-9]+}}: error[DT0001]: character outside the VHDL character set
-- CHECK: error[DT0018]: character cannot begin a token
-- CHECK: error[DT0018]: character cannot begin a token
-- CHECK-NOT: error
