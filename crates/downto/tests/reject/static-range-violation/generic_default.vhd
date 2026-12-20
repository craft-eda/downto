library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

entity sat_counter is
  generic (
    WIDTH : positive := 0;
    STEP  : positive := 1
  );
  port (
    clk  : in  std_ulogic;
    rst  : in  std_ulogic;
    inc  : in  std_ulogic;
    full : out std_ulogic;
    q    : out unsigned(WIDTH - 1 downto 0)
  );
end entity sat_counter;

architecture rtl of sat_counter is
  signal count : unsigned(WIDTH - 1 downto 0) := (others => '0');
begin
  count_p : process (clk) is
  begin
    if rising_edge(clk) then
      if rst = '1' then
        count <= (others => '0');
      elsif inc = '1' and count /= (count'range => '1') then
        count <= count + STEP;
      end if;
    end if;
  end process count_p;
  full <= and count;
  q    <= count;
end architecture rtl;
