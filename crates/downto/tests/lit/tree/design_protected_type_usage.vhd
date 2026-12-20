package counters is
  type counter_t is protected
    procedure increment(by : natural := 1);
    impure function value return natural;
  end protected counter_t;
end package;

package body counters is
  type counter_t is protected body
    variable count : natural := 0;
    procedure increment(by : natural := 1) is
    begin
      count := count + by;
    end procedure;
    impure function value return natural is
    begin
      return count;
    end function;
  end protected body counter_t;
end package body;

use work.counters.all;
entity tb is
end entity;

architecture sim of tb is
  shared variable hits : counter_t;
begin
  producer: process is
  begin
    for i in 1 to 10 loop
      hits.increment;
      if i mod 2 = 0 then
        hits.increment(by => 2);
      end if;
      wait for 1 ns;
    end loop;
    wait;
  end process;

  checker: process is
  begin
    wait for 20 ns;
    assert hits.value = 20 report "bad count" severity error;
    wait;
  end process;
end architecture;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: PackageDeclaration@0..175
-- CHECK: ProtectedTypeDefinition@40..161
-- CHECK: PackageBody@177..515
-- CHECK: ProtectedTypeBody@222..496
-- CHECK: VariableDeclaration@241..271
-- CHECK: SubprogramBody@276..373
-- CHECK: SequentialStatements@334..354
-- CHECK: SimpleVariableAssignment@334..354
-- CHECK: SubprogramBody@378..465
-- CHECK: SequentialStatements@434..447
-- CHECK: ReturnStatement@434..447
-- CHECK: ArchitectureBody@566..1001
-- CHECK: VariableDeclaration@594..627
-- CHECK: ProcessStatement@636..845
-- CHECK: SequentialStatements@669..830
-- CHECK: SequentialStatements@697..806
-- CHECK: ProcedureCallStatement@697..712
-- CHECK: IfStatement@719..785
-- CHECK: SequentialStatements@747..771
-- CHECK: ProcedureCallStatement@747..771
-- CHECK: ProcessStatement@849..983
-- CHECK: SequentialStatements@881..968
