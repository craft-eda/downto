library ieee;
use ieee.std_logic_1164.all;

entity lane_sync is
  generic (LANES : positive := 4);
  port (
    clk      : in  std_ulogic;
    async_in : in  std_ulogic_vector(LANES - 1 downto 0);
    sync_out : out std_ulogic_vector(LANES - 1 downto 0)
  );
end entity lane_sync;

architecture rtl of lane_sync is
  type stage_t is array (0 to 1) of std_ulogic_vector(LANES - 1 downto 0);
  signal stages : stage_t := (others => (others => '0'));
begin
  per_lane : for lane in 0 to LANES - 1 generate
    signal meta, stable : std_ulogic := '0';
  begin
    sample : process (clk) is
    begin
      if rising_edge(clk) then
        meta   <= async_in(lane);
        stable <= meta;
      end if;
    end process sample;
    sync_out(lane_idx) <= stable;
  end generate per_lane;
end architecture rtl;
