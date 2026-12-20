library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.stats_pkg.all;

entity stat_unit is
  generic (
    WIDTH      : positive := 16;
    BINS       : positive := 8;
    COUNT_BITS : positive := 12
  );
  port (
    clk     : in  std_ulogic;
    clear   : in  std_ulogic;
    valid   : in  std_ulogic;
    sample  : in  unsigned(WIDTH - 1 downto 0);
    minimum : out unsigned(WIDTH - 1 downto 0);
    maximum : out unsigned(WIDTH - 1 downto 0);
    total   : out unsigned(WIDTH + COUNT_BITS - 1 downto 0);
    counts  : out count_array(0 to BINS - 1)(COUNT_BITS - 1 downto 0)
  );
end entity stat_unit;

architecture rtl of stat_unit is
  constant SEL_BITS : natural := bin_bits(BINS);
  signal lo, hi : unsigned(WIDTH - 1 downto 0);
  signal acc    : unsigned(total'range);
  signal hist   : count_array(counts'range)(COUNT_BITS - 1 downto 0);
begin
  assert SEL_BITS <= WIDTH report "more bins than sample values" severity failure;

  update : process (clk) is
    variable bin : natural;
  begin
    if rising_edge(clk) then
      if clear = '1' then
        lo   <= (others => '1');
        hi   <= (others => '0');
        acc  <= (others => '0');
        hist <= (others => (others => '0'));
      elsif valid = '1' then
        if sample < lo then
          lo <= sample;
        end if;
        if sample > hi then
          hi <= sample;
        end if;
        acc <= acc + sample;
        if SEL_BITS = 0 then
          bin := 0;
        else
          bin := to_integer(sample(WIDTH - 1 downto WIDTH - SEL_BITS)) * BINS / 2 ** SEL_BITS;
        end if;
        hist(bin) <= hist(bin) + 1;
      end if;
    end if;
  end process update;

  minimum <= lo;
  maximum <= hi;
  total   <= acc;
  counts  <= hist;
end architecture rtl;
