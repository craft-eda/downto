library ieee;
use ieee.std_logic_1164.all;

entity lane_sync is
  generic (W : positive := 8);
  port (
    clk : in  std_ulogic;
    d   : in  std_ulogic_vector(W - 1 downto 0);
    q   : out std_ulogic_vector(W - 1 downto 0)
  );
end entity lane_sync;

architecture rtl of lane_sync is
  signal meta : std_ulogic_vector(W - 1 downto 0);
begin
  sync : process (clk) is
  begin
    if rising_edge(clk) then
      meta <= d;
      q    <= meta;
    end if;
  end process sync;
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;

entity bus_sync is
  generic (LANES : positive := 4; W : positive := 8);
  port (
    clk     : in  std_ulogic;
    bus_in  : in  std_ulogic_vector(LANES * W - 1 downto 0);
    bus_out : out std_ulogic_vector(LANES * W - 1 downto 0)
  );
end entity bus_sync;

architecture rtl of bus_sync is
begin
  lane : for i in 0 to LANES - 1 generate
    u : entity work.lane_sync
      generic map (W => W)
      port map (clk => clk,
                d => bus_in(i * W + W - 1 downto i * W + 1),
                q => bus_out(i * W + W - 1 downto i * W));
  end generate lane;
end architecture rtl;
