library ieee;
use ieee.std_logic_1164.all;

entity filter_slice is
  port (
    clk : in  std_ulogic;
    x   : in  std_ulogic;
    y   : out std_ulogic
  );
end entity filter_slice;

architecture rtl of filter_slice is
  signal acc : std_ulogic := '0';
begin
  run : process (clk) is
  begin
    if rising_edge(clk) then
      acc <= acc xor x;
    end if;
  end process run;
  y <= acc;
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;

entity filter_bank is
  port (
    clk : in  std_ulogic;
    x   : in  std_ulogic;
    y   : out std_ulogic
  );
end entity filter_bank;

architecture rtl of filter_bank is
  component slice_c is
    port (clk : in std_ulogic; x : in std_ulogic; y : out std_ulogic);
  end component slice_c;
  for all : slice_c use entity work.filter_bank;
  signal mid : std_ulogic;
begin
  s0 : component slice_c port map (clk => clk, x => x, y => mid);
  y <= mid;
end architecture rtl;
