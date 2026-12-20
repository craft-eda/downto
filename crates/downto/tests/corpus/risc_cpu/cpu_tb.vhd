library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use std.env.finish;

library cpu_lib;
use cpu_lib.isa_pkg.word;
use work.programs.all;

entity cpu_tb is
  generic (
    KIND      : program_kind := SUM_SERIES;
    N         : natural := 12;
    ADDR_BITS : positive := 6;
    TIMEOUT   : positive := 2000
  );
end entity cpu_tb;

architecture sim of cpu_tb is
  constant WANT : natural := expected(KIND, N);
  signal clk    : std_ulogic := '0';
  signal rst    : std_ulogic := '1';
  signal halted : std_ulogic;
  signal result : word;
begin
  clk <= not clk after 5 ns;
  rst <= '0' after 22 ns;

  dut : entity work.cpu_top
    generic map (ADDR_BITS => ADDR_BITS, KIND => KIND, N => N)
    port map (clk => clk, rst => rst, halted => halted, result => result);

  monitor : process is
  begin
    for cycle in 1 to TIMEOUT loop
      wait until rising_edge(clk);
      if halted = '1' then
        wait until rising_edge(clk);
        assert to_integer(unsigned(result)) = WANT
          report program_kind'image(KIND) & " produced " & to_hstring(result)
                 & ", expected " & integer'image(WANT)
          severity error;
        report "halted after " & integer'image(cycle) & " cycles";
        finish;
      end if;
    end loop;
    report "timeout" severity failure;
  end process monitor;
end architecture sim;
