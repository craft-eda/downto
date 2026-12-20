library ctx_lib;
context ctx_lib.board_ctx;

library std;
use std.env.all;

entity panel_tb is
  generic (BUTTONS : positive := 6);
end entity panel_tb;

library ctx_lib;
use ctx_lib.units_pkg.all;

architecture sim of panel_tb is
  constant CLK_FREQ : frequency := 25 MHz;
  constant PERIOD   : time := period_of(CLK_FREQ);

  signal clk     : std_ulogic := '0';
  signal raw     : std_ulogic_vector(BUTTONS - 1 downto 0) := (others => '0');
  signal pressed : std_ulogic_vector(BUTTONS - 1 downto 0);
  signal count   : unsigned(7 downto 0);
  signal code    : unsigned(7 downto 0);
begin
  clk <= not clk after PERIOD / 2;

  dut : entity work.button_panel
    generic map (BUTTONS => BUTTONS, CLK_FREQ => CLK_FREQ)
    port map (clk, raw, pressed, count, code);

  stimulus : process is
    use ctx_lib.bits_pkg.all;
  begin
    raw <= (others => '1');
    wait for 3 * PERIOD;
    raw <= (others => '0');
    wait for (8 + BUTTONS) * PERIOD;
    assert popcount(pressed) = 0 report "glitch passed the debouncer" severity error;
    for i in 0 to BUTTONS - 1 loop
      raw(i) <= '1';
    end loop;
    wait for (8 + BUTTONS) * PERIOD;
    assert to_integer(count) = BUTTONS report "count is " & to_string(to_integer(count)) severity error;
    assert pressed = reverse(reverse(raw)) severity error;
    finish;
  end process stimulus;
end architecture sim;
