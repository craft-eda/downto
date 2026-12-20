library ieee;
use ieee.std_logic_1164.all;

entity clk_gate is
  generic (GATED : boolean := true);
  port (
    clk    : in  std_ulogic;
    enable : in  std_ulogic;
    gclk   : out std_ulogic
  );
end entity clk_gate;

architecture rtl of clk_gate is
  signal latched : std_ulogic := '0';
begin
  gate : if on_path : GATED generate
    hold : process (clk, enable) is
    begin
      if clk = '0' then
        latched <= enable;
      end if;
    end process hold;
    gclk <= clk and latched;
  else off_path : generate
    gclk <= clk;
  end generate gate;
  latched_copy : assert on_path = '1' or GATED severity note;
end architecture rtl;
