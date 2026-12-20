library ctx_lib;
context ctx_lib.board_ctx;

entity debouncer is
  generic (
    CLK_FREQ : frequency := 50 MHz;
    SETTLE   : time := 20 us
  );
  port (
    clk    : in  std_ulogic;
    raw    : in  std_ulogic;
    stable : out std_ulogic
  );
end entity debouncer;

architecture rtl of debouncer is
  use ctx_lib.units_pkg.cycles_for;

  constant HOLD : natural := cycles_for(CLK_FREQ, SETTLE);
  signal sync   : std_ulogic_vector(1 downto 0) := "00";
  signal timer  : natural range 0 to HOLD := 0;
  signal level  : std_ulogic := '0';
begin
  assert HOLD > 1 report "settle time shorter than two clock periods" severity failure;

  filter : process (clk) is
  begin
    if rising_edge(clk) then
      sync <= sync(0) & raw;
      if sync(1) = level then
        timer <= 0;
      elsif timer = HOLD then
        level <= sync(1);
        timer <= 0;
      else
        timer <= timer + 1;
      end if;
    end if;
  end process filter;

  stable <= level;
end architecture rtl;

library ctx_lib;
context ctx_lib.board_ctx;
use ctx_lib.units_pkg.all;

entity button_panel is
  generic (
    BUTTONS  : positive := 6;
    CLK_FREQ : frequency := 25 MHz
  );
  port (
    clk     : in  std_ulogic;
    raw     : in  std_ulogic_vector(BUTTONS - 1 downto 0);
    pressed : out std_ulogic_vector(BUTTONS - 1 downto 0);
    count   : out unsigned(7 downto 0);
    code    : out unsigned(7 downto 0)
  );
end entity button_panel;

architecture rtl of button_panel is
  use ieee.numeric_std."+";

  constant SETTLE_TIME : time := 4 * period_of(CLK_FREQ);
  signal clean : std_ulogic_vector(BUTTONS - 1 downto 0);
  signal ticks : unsigned(7 downto 0) := (others => '0');
begin
  inputs : for i in raw'range generate
    use ctx_lib.units_pkg.cycles_for;
    constant SETTLE : time := SETTLE_TIME + i * period_of(CLK_FREQ);
  begin
    db : entity work.debouncer
      generic map (CLK_FREQ => CLK_FREQ, SETTLE => SETTLE)
      port map (clk => clk, raw => raw(i), stable => clean(i));
    assert cycles_for(CLK_FREQ, SETTLE) = 4 + i severity failure;
  end generate inputs;

  summary : block is
    use ctx_lib.bits_pkg.reverse;
  begin
    pressed <= reverse(reverse(clean));
    count   <= to_unsigned(popcount(clean), count'length);
  end block summary;

  timebase : process (clk) is
    use ieee.numeric_std.resize;
  begin
    if rising_edge(clk) then
      ticks <= ticks + 1;
      code  <= to_gray(resize(ticks, code'length));
    end if;
  end process timebase;
end architecture rtl;
