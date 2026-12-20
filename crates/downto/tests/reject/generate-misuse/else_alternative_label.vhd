library ieee;
use ieee.std_logic_1164.all;

entity clock_gate is
  generic (USE_LATCH : boolean := false);
  port (
    clk    : in  std_ulogic;
    enable : in  std_ulogic;
    gclk   : out std_ulogic
  );
end entity clock_gate;

architecture rtl of clock_gate is
  signal en_latched : std_ulogic := '0';
begin
  gate : if latch_alt : USE_LATCH generate
    process (clk, enable) is
    begin
      if clk = '0' then
        en_latched <= enable;
      end if;
    end process;
    gclk <= clk and en_latched;
  else latch_alt : generate
    gclk <= clk and enable;
  end generate gate;

  assert not USE_LATCH or en_latched = en_latched severity note;
end architecture rtl;
