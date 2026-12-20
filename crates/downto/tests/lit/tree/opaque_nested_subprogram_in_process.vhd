architecture rtl of e is
begin
  process
    function f return bit is begin return '0'; end;
    procedure q is begin null; end procedure;
    type r is record a : bit; end record;
    type u is range 0 to 9 units x; y = 10 x; end units;
  begin
    wait;
  end process;
end;
package later is end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: ArchitectureBody@0..275
-- CHECK-NEXT: Architecture@0..12 architecture
-- CHECK-NEXT: DefiningName@13..16
-- CHECK: Of@17..19 of
-- CHECK-NEXT: SimpleName@20..21
-- CHECK: Is@22..24 is
-- CHECK-NEXT: DeclarativePart@25..25
-- CHECK-NEXT: Begin@25..30 begin
-- CHECK-NEXT: OpaqueStatements@33..270
-- CHECK: End@271..274 end
-- CHECK-NEXT: Semicolon@274..275 ;
-- CHECK: PackageDeclaration@276..297
-- CHECK-NOT: error[
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
