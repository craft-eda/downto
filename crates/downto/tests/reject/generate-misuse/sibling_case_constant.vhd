library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

entity baud_div is
  generic (SPEED : natural range 0 to 1 := 0);
  port (
    clk  : in  std_ulogic;
    tick : out std_ulogic
  );
end entity baud_div;

architecture rtl of baud_div is
  signal count : unsigned(15 downto 0) := (others => '0');
begin
  divider : case SPEED generate
    when slow : 0 =>
      constant LIMIT : natural := 5208;
    begin
      tick <= '1' when count = LIMIT else '0';
    end slow;
    when fast : 1 =>
    begin
      tick <= '1' when count = LIMIT / 4 else '0';
    end fast;
  end generate divider;

  run : process (clk) is
  begin
    if rising_edge(clk) then
      count <= count + 1;
    end if;
  end process run;
end architecture rtl;
