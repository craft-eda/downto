architecture rtl of e is
begin
  p : process (clk) is
  begin
    if a then
      case s is when others => null; end case;
    elsif b then
      for i in 0 to 3 loop null; end loop;
    end if;
  end process p;
  b : block is begin end block b;
  g : for i in 0 to 1 generate end generate;
end architecture rtl;
entity next_unit is end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: ArchitectureBody@0..312
-- CHECK-NEXT: Architecture@0..12 architecture
-- CHECK-NEXT: DefiningName@13..16
-- CHECK: Of@17..19 of
-- CHECK-NEXT: SimpleName@20..21
-- CHECK: Is@22..24 is
-- CHECK-NEXT: DeclarativePart@25..25
-- CHECK-NEXT: Begin@25..30 begin
-- CHECK-NEXT: OpaqueStatements@33..290
-- CHECK: End@291..294 end
-- CHECK-NEXT: Architecture@295..307 architecture
-- CHECK-NEXT: ClosingName@308..311
-- CHECK: Semicolon@311..312 ;
-- CHECK: EntityDeclaration@313..337
-- CHECK-NOT: error[
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
