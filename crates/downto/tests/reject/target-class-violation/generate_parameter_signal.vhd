library ieee;
use ieee.std_logic_1164.all;

entity lane_ids is
  generic (LANES : positive := 4);
  port (
    clk     : in  std_ulogic;
    active  : in  std_ulogic_vector(LANES - 1 downto 0);
    last_id : out natural range 0 to LANES - 1
  );
end entity lane_ids;

architecture rtl of lane_ids is
  signal ids : natural range 0 to LANES - 1 := 0;
begin
  per_lane : for lane in 0 to LANES - 1 generate
    capture : process (clk) is
    begin
      if rising_edge(clk) and active(lane) = '1' then
        lane <= ids;
      end if;
    end process capture;
  end generate per_lane;
  last_id <= ids;
end architecture rtl;
