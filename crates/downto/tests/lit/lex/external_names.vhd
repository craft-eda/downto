-- RUN: downto lex %s | FileCheck %s
-- External names with absolute, relative and package paths.
alias q is <<signal .tb.dut.q : std_logic>>;
alias c is <<constant ^.^.cfg.width : natural>>;
alias v is <<variable @lib.pkg.count : integer>>;
-- CHECK: DoubleLess <<
-- CHECK-NEXT: Signal signal
-- CHECK-NEXT: Whitespace
-- CHECK-NEXT: Dot .
-- CHECK-NEXT: Identifier tb
-- CHECK: Identifier std_logic
-- CHECK-NEXT: DoubleGreater >>
-- CHECK-NEXT: Semicolon ;
-- CHECK: Constant constant
-- CHECK-NEXT: Whitespace
-- CHECK-NEXT: Caret ^
-- CHECK-NEXT: Dot .
-- CHECK-NEXT: Caret ^
-- CHECK-NEXT: Dot .
-- CHECK-NEXT: Identifier cfg
-- CHECK: Variable variable
-- CHECK-NEXT: Whitespace
-- CHECK-NEXT: At @
-- CHECK-NEXT: Identifier lib
-- CHECK: DoubleGreater >>
