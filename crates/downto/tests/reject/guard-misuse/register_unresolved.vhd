library ieee;
use ieee.std_logic_1164.all;

entity hold_register is
  port (
    clk_phase : in  std_ulogic;
    din       : in  std_ulogic;
    dout      : out std_ulogic
  );
end entity hold_register;

architecture rtl of hold_register is
  signal stored : std_ulogic register;
begin
  sample : block (clk_phase = '1') is
  begin
    stored <= guarded din;
  end block sample;

  dout <= stored;

  watch : process (stored) is
  begin
    if stored = 'X' then
      report "unknown value held" severity warning;
    end if;
  end process watch;
end architecture rtl;
