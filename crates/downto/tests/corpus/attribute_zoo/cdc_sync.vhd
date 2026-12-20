library ieee;
use ieee.std_logic_1164.all;
use work.cdc_attrs_pkg.all;

entity cdc_sync is
  generic (
    WIDTH  : positive := 1;
    STAGES : positive := DEFAULT_STAGES
  );
  port (
    dst_clk : in  std_ulogic;
    async_d : in  std_ulogic_vector(WIDTH - 1 downto 0);
    sync_q  : out std_ulogic_vector(WIDTH - 1 downto 0)
  );
  attribute owner of cdc_sync : entity is "infrastructure";
  attribute clock_domain of sync_q : signal is "dst";
end entity cdc_sync;

architecture rtl of cdc_sync is
  type chain_t is array (1 to STAGES) of std_ulogic_vector(WIDTH - 1 downto 0);
  signal chain : chain_t := (others => (others => '0'));
  signal state : sync_state_t := idle;
  attribute async_reg of chain : signal is true;
  attribute keep of all : signal is true;
  attribute owner of rtl : architecture is "infrastructure";
  attribute stage_count of chain : signal is STAGES;
  attribute clock_domain of shift : label is "dst";
begin
  assert STAGES >= 2 report cdc_sync'path_name & ": needs at least two stages" severity failure;

  shift : process (dst_clk) is
  begin
    if rising_edge(dst_clk) then
      chain <= async_d & chain(1 to STAGES - 1);
      state <= sync_state_t'rightof(state) when state /= sync_state_t'right else sync_state_t'left;
    end if;
  end process shift;

  sync_q <= chain(STAGES);
end architecture rtl;
