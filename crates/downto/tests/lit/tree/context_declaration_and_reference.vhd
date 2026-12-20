context ctx is
  library ieee;
  use ieee.std_logic_1164.all;
  context work.base;
end context ctx;
context work.ctx;
entity e is end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: ContextDeclaration@0..99
-- CHECK-NEXT: Context@0..7 context
-- CHECK-NEXT: DefiningName@8..11
-- CHECK-NEXT: Identifier@8..11 ctx
-- CHECK-NEXT: Is@12..14 is
-- CHECK-NEXT: LibraryClause@17..30
-- CHECK-NEXT: Library@17..24 library
-- CHECK-NEXT: SimpleName@25..29
-- CHECK: Semicolon@29..30 ;
-- CHECK-NEXT: UseClause@33..61
-- CHECK-NEXT: Use@33..36 use
-- CHECK-NEXT: SelectedName@37..60
-- CHECK: Semicolon@60..61 ;
-- CHECK-NEXT: ContextReference@64..82
-- CHECK-NEXT: Context@64..71 context
-- CHECK-NEXT: SelectedName@72..81
-- CHECK: Semicolon@81..82 ;
-- CHECK-NEXT: End@83..86 end
-- CHECK-NEXT: Context@87..94 context
-- CHECK-NEXT: ClosingName@95..98
-- CHECK-NEXT: Identifier@95..98 ctx
-- CHECK-NEXT: Semicolon@98..99 ;
-- CHECK: ContextReference@100..117
-- CHECK-NEXT: Context@100..107 context
-- CHECK-NEXT: SelectedName@108..116
-- CHECK-NEXT: SimpleName@108..112
-- CHECK: Dot@112..113 .
-- CHECK-NEXT: Identifier@113..116 ctx
-- CHECK-NEXT: Semicolon@116..117 ;
-- CHECK-NOT: error[
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
