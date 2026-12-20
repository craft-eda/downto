-- RUN: downto lex %s | FileCheck %s
-- Reserved words are case-insensitive, including the VHDL-2008 additions.
CONTEXT project_ctx IS
  LIBRARY ieee; Use ieee.std_logic_1164.ALL;
END CONTEXT;
vunit check_fifo (fifo) {
  Assume_Guarantee always ready;
  RESTRICT_GUARANTEE {req};
  fairness ack;
}
-- CHECK: Context CONTEXT
-- CHECK-NEXT: Whitespace
-- CHECK-NEXT: Identifier project_ctx
-- CHECK-NEXT: Whitespace
-- CHECK-NEXT: Is IS
-- CHECK: Library LIBRARY
-- CHECK: Use Use
-- CHECK: All ALL
-- CHECK: End END
-- CHECK: Context CONTEXT
-- CHECK: Vunit vunit
-- CHECK: LeftBrace {
-- CHECK: AssumeGuarantee Assume_Guarantee
-- CHECK: Identifier always
-- CHECK: RestrictGuarantee RESTRICT_GUARANTEE
-- CHECK: Fairness fairness
-- CHECK: RightBrace }
-- CHECK-NOT: Invalid
