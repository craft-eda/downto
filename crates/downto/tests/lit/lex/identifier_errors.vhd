-- RUN: not downto lex %s 2>&1 | FileCheck %s
-- Misplaced underscores and non-letters keep identifier recovery local.
signal data__bus, valid_, _ready : bit;
signal a×b : bit;
-- CHECK: Identifier data__bus
-- CHECK: Comma ,
-- CHECK: Identifier valid_
-- CHECK: Identifier _ready
-- CHECK: Identifier a
-- CHECK-NEXT: Invalid ×
-- CHECK-NEXT: Identifier b
-- CHECK: error[DT0003]: invalid underscore in basic identifier
-- CHECK-NEXT: error[DT0003]: invalid underscore in basic identifier
-- CHECK-NEXT: error[DT0003]: invalid underscore in basic identifier
-- CHECK-NEXT: error[DT0018]: character cannot begin a token
-- CHECK-NOT: error
