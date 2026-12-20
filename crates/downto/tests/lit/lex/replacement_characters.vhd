-- RUN: downto lex %s | FileCheck %s
-- VHDL-93 replacement characters: `!` for `|`, `%` for `"`, `:` for `#`.
case op is
  when add ! sub => msg := %arith%;
  when others => code := 16:7F: + X%FF%;
end case;
-- CHECK: Identifier add
-- CHECK-NEXT: Whitespace
-- CHECK-NEXT: Bar !
-- CHECK: StringLiteral %arith%
-- CHECK: BasedLiteral 16:7F:
-- CHECK: BitStringLiteral X%FF%
-- CHECK-NEXT: Semicolon ;
