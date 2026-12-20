library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

entity lane_adders is
  generic (LANES : positive := 4; WIDTH : positive := 8);
  port (
    clk  : in  std_ulogic;
    a, b : in  std_ulogic_vector(LANES * WIDTH - 1 downto 0);
    sum  : out std_ulogic_vector(LANES * WIDTH - 1 downto 0)
  );
end entity lane_adders;

architecture rtl of lane_adders is
begin
  lane : for i in 0 to LANES - 1 generate
    signal partial : unsigned;
  begin
    add : process (clk) is
    begin
      if rising_edge(clk) then
        partial <= unsigned(a((i + 1) * WIDTH - 1 downto i * WIDTH)) +
                   unsigned(b((i + 1) * WIDTH - 1 downto i * WIDTH));
      end if;
    end process add;
    sum((i + 1) * WIDTH - 1 downto i * WIDTH) <= std_ulogic_vector(partial);
  end generate lane;
end architecture rtl;
