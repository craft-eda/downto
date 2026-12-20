library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.sine_pkg.all;

-- Full-cycle sine lookup built from a quarter-wave table.
entity sine_rom is
  generic (
    ADDR_BITS : positive range 3 to 16 := 10;
    DATA_BITS : positive range 4 to 24 := 12
  );
  port (
    clk    : in  std_ulogic;
    phase  : in  unsigned(ADDR_BITS - 1 downto 0);
    sample : out signed(DATA_BITS - 1 downto 0)
  );
end entity sine_rom;

architecture rtl of sine_rom is
  constant ROM : sample_table := quarter_wave(ADDR_BITS, DATA_BITS);
  subtype index_t is natural range ROM'range;

  signal negate : std_ulogic;
  signal value  : natural range 0 to 2 ** (DATA_BITS - 1) - 1;
begin
  assert is_monotonic(ROM) report "quarter wave must rise monotonically" severity failure;
  assert ROM(ROM'high) <= 2 ** (DATA_BITS - 1) - 1 report "table overflows" severity failure;

  lookup : process (clk) is
    variable index  : index_t;
    variable offset : unsigned(ADDR_BITS - 3 downto 0);
  begin
    if rising_edge(clk) then
      offset := phase(offset'range);
      if phase(ADDR_BITS - 2) = '1' then
        offset := not offset;
      end if;
      index  := to_integer(offset);
      value  <= ROM(index);
      negate <= phase(ADDR_BITS - 1);
    end if;
  end process lookup;

  sample <= -to_signed(value, DATA_BITS) when negate = '1' else to_signed(value, DATA_BITS);
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

-- Direct digital synthesiser: a phase accumulator feeding the sine table.
entity dds is
  generic (
    ACC_BITS   : positive := 24;
    PHASE_BITS : positive := 10;
    DATA_BITS  : positive := 12
  );
  port (
    clk    : in  std_ulogic;
    rst    : in  std_ulogic;
    step   : in  unsigned(ACC_BITS - 1 downto 0);
    wave   : out signed(DATA_BITS - 1 downto 0)
  );
end entity dds;

architecture rtl of dds is
  signal acc : unsigned(ACC_BITS - 1 downto 0);
begin
  assert PHASE_BITS <= ACC_BITS severity failure;

  accumulate : process (clk) is
  begin
    if rising_edge(clk) then
      if rst = '1' then
        acc <= (others => '0');
      else
        acc <= acc + step;
      end if;
    end if;
  end process accumulate;

  rom : entity work.sine_rom
    generic map (ADDR_BITS => PHASE_BITS, DATA_BITS => DATA_BITS)
    port map (clk => clk, phase => acc(acc'high downto acc'high - PHASE_BITS + 1), sample => wave);
end architecture rtl;
