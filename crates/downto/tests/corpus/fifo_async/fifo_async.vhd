library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.gray_pkg.all;

entity fifo_async is
  generic (
    WIDTH      : positive := 8;
    DEPTH      : positive := 32;
    SYNC_DEPTH : positive := 2
  );
  port (
    wr_clk  : in  std_ulogic;
    wr_rst  : in  std_ulogic;
    wr_en   : in  std_ulogic;
    wr_data : in  std_ulogic_vector(WIDTH - 1 downto 0);
    full    : out std_ulogic;
    rd_clk  : in  std_ulogic;
    rd_rst  : in  std_ulogic;
    rd_en   : in  std_ulogic;
    rd_data : out std_ulogic_vector(WIDTH - 1 downto 0);
    empty   : out std_ulogic
  );
end entity fifo_async;

architecture rtl of fifo_async is
  constant ABITS : natural := log2_exact(DEPTH);
  subtype ptr_t is unsigned(ABITS downto 0);
  subtype gray_t is std_ulogic_vector(ABITS downto 0);

  component sync_bits is
    generic (
      WIDTH  : positive := 1;
      STAGES : positive range 2 to 4 := 2
    );
    port (
      clk : in  std_ulogic;
      d   : in  std_ulogic_vector(WIDTH - 1 downto 0);
      q   : out std_ulogic_vector(WIDTH - 1 downto 0)
    );
  end component sync_bits;

  type ram_t is array (0 to DEPTH - 1) of std_ulogic_vector(WIDTH - 1 downto 0);
  signal ram : ram_t;

  signal wr_bin, rd_bin             : ptr_t := (others => '0');
  signal wr_gray, rd_gray           : gray_t := (others => '0');
  signal wr_gray_sync, rd_gray_sync : gray_t;
  signal full_i, empty_i            : std_ulogic;

  function full_pattern(g : gray_t) return gray_t is
  begin
    return not g(g'high downto g'high - 1) & g(g'high - 2 downto 0);
  end function;
begin
  assert ABITS >= 2 report "depth must be at least 4" severity failure;

  write_side : process (wr_clk) is
    variable next_bin : ptr_t;
  begin
    if rising_edge(wr_clk) then
      if wr_rst = '1' then
        wr_bin  <= (others => '0');
        wr_gray <= (others => '0');
      elsif wr_en = '1' and full_i = '0' then
        ram(to_integer(wr_bin(ABITS - 1 downto 0))) <= wr_data;
        next_bin := wr_bin + 1;
        wr_bin   <= next_bin;
        wr_gray  <= to_gray(next_bin);
      end if;
    end if;
  end process write_side;

  read_side : process (rd_clk) is
    variable next_bin : ptr_t;
  begin
    if rising_edge(rd_clk) then
      if rd_rst = '1' then
        rd_bin  <= (others => '0');
        rd_gray <= (others => '0');
      elsif rd_en = '1' and empty_i = '0' then
        next_bin := rd_bin + 1;
        rd_bin   <= next_bin;
        rd_gray  <= to_gray(next_bin);
      end if;
    end if;
  end process read_side;

  rd_data <= ram(to_integer(rd_bin(ABITS - 1 downto 0)));

  sync_rd_to_wr : component sync_bits
    generic map (WIDTH => gray_t'length, STAGES => SYNC_DEPTH)
    port map (clk => wr_clk, d => rd_gray, q => rd_gray_sync);

  sync_wr_to_rd : sync_bits
    generic map (gray_t'length, SYNC_DEPTH)
    port map (rd_clk, wr_gray, wr_gray_sync);

  full_i  <= '1' when wr_gray = full_pattern(rd_gray_sync) else '0';
  empty_i <= '1' when rd_gray = wr_gray_sync else '0';
  full    <= full_i;
  empty   <= empty_i;
end architecture rtl;
