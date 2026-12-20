package ring_cfg is
  constant ENTRIES : natural := 0;
  constant START   : natural := 37 mod ENTRIES;
end package ring_cfg;

library ieee;
use ieee.std_logic_1164.all;
use work.ring_cfg.all;

entity ring_ptr is
  port (
    clk  : in  std_ulogic;
    rst  : in  std_ulogic;
    adv  : in  std_ulogic;
    ptr  : out natural
  );
end entity ring_ptr;

architecture rtl of ring_ptr is
  signal p : natural := START;
begin
  step : process (clk) is
  begin
    if rising_edge(clk) then
      if rst = '1' then
        p <= START;
      elsif adv = '1' then
        p <= p + 1;
      end if;
    end if;
  end process step;
  ptr <= p;
end architecture rtl;
