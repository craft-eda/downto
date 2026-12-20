library ieee;
use ieee.std_logic_1164.all;

entity timing_paths is
  port (
    clk      : in  std_ulogic;
    a, b, c  : in  std_ulogic;
    y        : out std_ulogic
  );
end entity timing_paths;

architecture rtl of timing_paths is
  attribute false_path : boolean;
  signal ra, rb, rc : std_ulogic := '0';
  attribute false_path of others : signal is false;
  attribute false_path of rc : signal is true;
begin
  regs : process (clk) is
  begin
    if rising_edge(clk) then
      ra <= a;
      rb <= b;
      rc <= c;
    end if;
  end process regs;
  y <= ra xor rb xor rc;
end architecture rtl;
