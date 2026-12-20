use work.std_cells.all;
use work.lowpower_cells.all;

entity reset_sync is
  generic (STAGES : positive := 2);
  port (
    clk       : in  bit;
    async_rst : in  bit;
    sync_rst  : out bit
  );
end entity reset_sync;

architecture structural of reset_sync is
  signal chain : bit_vector(0 to STAGES) := (others => '1');
begin
  chain(0) <= async_rst;

  chain_gen : for i in 1 to STAGES generate
    cell : component sync_cell
      port map (clk => clk, d => chain(i - 1), q => chain(i));
  end generate chain_gen;

  sync_rst <= chain(STAGES);
end architecture structural;
