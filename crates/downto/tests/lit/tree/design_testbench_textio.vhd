library ieee;
use ieee.std_logic_1164.all;
use std.textio.all;

entity dut is
  port (clk : in std_ulogic; d : in integer; q : out integer);
end entity;
architecture rtl of dut is
begin
  q <= d * 2 when rising_edge(clk);
end architecture;

library ieee;
use ieee.std_logic_1164.all;
use std.textio.all;

entity tb is
end entity;

architecture sim of tb is
  signal clk : std_ulogic := '0';
  signal d, q : integer := 0;
  signal done : boolean := false;
begin
  clk <= not clk after 5 ns when not done else '0';

  uut: entity work.dut(rtl) port map (clk => clk, d => d, q => q);

  stimulus: process is
    file vectors : text open read_mode is "vectors.txt";
    variable l : line;
    variable value : integer;
    variable good : boolean;
  begin
    while not endfile(vectors) loop
      readline(vectors, l);
      read(l, value, good);
      next when not good;
      d <= value;
      wait until rising_edge(clk);
      wait for 1 ns;
      assert q = 2 * value
        report "mismatch for " & integer'image(value)
        severity error;
    end loop;
    file_close(vectors);
    done <= true;
    report "done" severity note;
    wait;
  end process stimulus;

  watchdog: process
  begin
    wait for 1 ms;
    assert done report "timeout" severity failure;
    wait;
  end process;
end architecture sim;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: ArchitectureBody@153..239
-- CHECK: ArchitectureBody@331..1318
-- CHECK: ComponentInstantiation@516..580
-- CHECK: ProcessStatement@584..1172
-- CHECK: FileDeclaration@609..661
-- CHECK: LoopStatement@756..1062
-- CHECK: ProcedureCallStatement@794..815
-- CHECK: ProcedureCallStatement@822..843
-- CHECK: SimpleSignalAssignment@876..887
-- CHECK: WaitStatement@894..922
-- CHECK: WaitStatement@929..943
-- CHECK: AssertionStatement@950..1048
-- CHECK: ProcedureCallStatement@1067..1087
-- CHECK: SimpleSignalAssignment@1092..1105
-- CHECK: ReportStatement@1110..1138
-- CHECK: WaitStatement@1143..1148
-- CHECK: ProcessStatement@1176..1296
-- CHECK: WaitStatement@1206..1220
-- CHECK: AssertionStatement@1225..1271
-- CHECK: WaitStatement@1276..1281
