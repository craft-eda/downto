library ieee;
use ieee.std_logic_1164.all;
use work.lfsr_pkg.all;

entity lfsr is
  generic (
    WIDTH : positive := 16;
    SEED  : std_ulogic_vector := x"ACE1"
  );
  port (
    clk    : in  std_ulogic;
    rst    : in  std_ulogic;
    enable : in  std_ulogic;
    value  : out std_ulogic_vector(WIDTH - 1 downto 0);
    wrap   : out std_ulogic
  );
end entity lfsr;

architecture rtl of lfsr is
  constant MASK : std_ulogic_vector(WIDTH - 1 downto 0) := tap_mask(WIDTH);
  alias seed_n : std_ulogic_vector(SEED'length - 1 downto 0) is SEED;
  constant INIT : std_ulogic_vector(WIDTH - 1 downto 0) := seed_n(WIDTH - 1 downto 0);
  signal state : std_ulogic_vector(WIDTH - 1 downto 0);
begin
  assert SEED'length >= WIDTH report "seed narrower than register" severity failure;

  step : process (clk) is
  begin
    if rising_edge(clk) then
      if rst = '1' then
        state <= INIT;
      elsif enable = '1' then
        state <= next_state(state, MASK);
      end if;
    end if;
  end process step;

  value <= state;
  wrap  <= '1' when state = INIT else '0';
end architecture rtl;
