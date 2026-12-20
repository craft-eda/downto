library ieee;
use ieee.std_logic_1164.all;

entity lane_cfg is
  generic (LANES : positive := 4; LANE_BITS : positive := 8);
  port (bus_in : in std_ulogic_vector(LANES * LANE_BITS - 1 downto 0);
        parity : out std_ulogic_vector(LANES - 1 downto 0));
end entity lane_cfg;

architecture rtl of lane_cfg is
  function lane_ok(bits : positive) return boolean is
  begin
    if bits mod 4 /= 0 then
      report "lane width must be a multiple of four" severity failure;
    end if;
    return true;
  end function;
begin
  lane : for i in 0 to LANES - 1 generate
    constant OK : boolean := lane_ok(LANE_BITS);
  begin
    parity(i) <= xor bus_in((i + 1) * LANE_BITS - 1 downto i * LANE_BITS);
  end generate lane;
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;

entity link_top is
end entity link_top;

architecture rtl of link_top is
  constant LANE_W : positive := 10;
  signal data : std_ulogic_vector(3 * LANE_W - 1 downto 0) := (others => '0');
  signal par  : std_ulogic_vector(2 downto 0);
begin
  u : entity work.lane_cfg
    generic map (LANES => 3, LANE_BITS => LANE_W)
    port map (bus_in => data, parity => par);
end architecture rtl;
