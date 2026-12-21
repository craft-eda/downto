library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.periph_regs_pkg.all;
use std.env.finish;

entity periph_tb is
  generic (GPIO_BITS : positive := 12);
end entity periph_tb;

architecture sim of periph_tb is
  signal clk, rst : std_ulogic := '0';
  signal addr     : unsigned(7 downto 0) := x"00";
  signal wdata    : std_ulogic_vector(31 downto 0) := (others => '0');
  signal we       : std_ulogic := '0';
  signal rdata    : std_ulogic_vector(31 downto 0);
  signal gpio_i   : std_ulogic_vector(GPIO_BITS - 1 downto 0) := (others => 'H');
  signal gpio_o   : std_ulogic_vector(GPIO_BITS - 1 downto 0);
  signal irq      : std_ulogic;
  signal stop     : boolean := false;
begin
  literal_checks : process is
  begin
    assert \ctrl.mask\ = "000000001111" severity failure;
    assert \trim\ = "11111101" severity failure;
    assert \year\ = "1100011" severity failure;
    assert \perm\ = "001111" severity failure;
    assert \nibble\ = "1111" and \wide\ = "1111110000" severity failure;
    assert \tri\ = "0000ZZZZ" severity failure;
    assert SCALE_FACTOR = 248.0 and HALF_STEP = 12.0 severity failure;
    assert KILO = 1000 and ADDR_SPACE = 65536 and MAX_PRESCALE = 511 severity failure;
    assert BANNER(8) = DQUOTE and BANNER'length = 45 severity failure;
    assert EMPTY'length = 0 and \Back\\Slash\ = '\' severity failure;
    assert BIG_TIMEOUT = 16 us and TOLERANCE < 0.01 and AVOGADRO_LIKE > 1.0e23 severity failure;
    wait;
  end process literal_checks;

  clk <= not clk after 5 ns when not stop;

  dut : entity work.periph
    generic map (GPIO_BITS => GPIO_BITS, PRESCALE_HI => 15)
    port map (
      clk => clk, rst => rst, \bus addr\ => addr, \bus wdata\ => wdata, \bus we\ => we,
      \bus rdata\ => rdata, gpio_i => gpio_i, gpio_o => gpio_o, \IRQ\ => irq
    );

  stimulus : process is
  begin
    rst <= '1';
    wait until rising_edge(clk);
    rst <= '0';
    addr <= to_unsigned(OFFSET(\Prescale\), 8);
    wdata <= x"0000_0002";
    we <= '1';
    wait until rising_edge(clk);
    addr <= to_unsigned(OFFSET(\irq-mask\), 8);
    wdata <= x"0000_0004";
    wait until rising_edge(clk);
    we <= '0';
    addr <= to_unsigned(OFFSET(\STATUS\), 8);
    wait for 200 ns;
    assert unsigned(rdata) > 0 report describe(\STATUS\) & " never counted" severity error;
    report describe(decode(16#14#));
    stop <= true;
    wait for 10 ns;
    report "lexical_zoo: PASS";
    finish;
  end process stimulus;
end architecture sim;
