library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use ieee.numeric_std_unsigned.all;
use ieee.math_real.uniform;
use std.env.finish;

entity booth_mult_tb is
  generic (
    WIDTH   : positive := 9;
    LATENCY : positive := 2
  );
end entity booth_mult_tb;

architecture sim of booth_mult_tb is
  constant TAG_WIDTH : positive := 6;
  constant TRIALS    : positive := 2 ** TAG_WIDTH;

  type operand_log is array (0 to TRIALS - 1) of integer;

  signal clk       : std_ulogic := '0';
  signal rst       : std_ulogic := '1';
  signal in_valid  : std_ulogic := '0';
  signal in_tag    : std_ulogic_vector(TAG_WIDTH - 1 downto 0) := (others => '0');
  signal a, b      : signed(WIDTH - 1 downto 0) := (others => '0');
  signal out_valid : std_ulogic;
  signal out_tag   : std_ulogic_vector(TAG_WIDTH - 1 downto 0);
  signal product   : signed(2 * WIDTH - 1 downto 0);
  signal sent_a, sent_b : operand_log := (others => 0);
begin
  clk <= not clk after 5 ns;

  dut : entity work.booth_mult
    generic map (WIDTH => WIDTH, LATENCY => LATENCY, TAG_WIDTH => TAG_WIDTH)
    port map (clk, rst, in_valid, in_tag, a, b, out_valid, out_tag, product);

  drive : process is
    variable s1, s2 : positive := 17;
    variable r      : real;
    variable x, y   : integer;
  begin
    wait until falling_edge(clk);
    rst <= '0';
    for t in 0 to TRIALS - 1 loop
      uniform(s1, s2, r);
      x := integer(r * real(2 ** WIDTH - 1)) - 2 ** (WIDTH - 1);
      uniform(s1, s2, r);
      y := integer(r * real(2 ** WIDTH - 1)) - 2 ** (WIDTH - 1);
      if t = 0 then
        x := -2 ** (WIDTH - 1);
        y := x;
      end if;
      a <= to_signed(x, WIDTH);
      b <= to_signed(y, WIDTH);
      sent_a(t) <= x;
      sent_b(t) <= y;
      in_tag <= to_slv(t, TAG_WIDTH);
      in_valid <= '1';
      wait until falling_edge(clk);
    end loop;
    in_valid <= '0';
    wait;
  end process drive;

  check : process is
    variable received : natural := 0;
    variable index    : natural;
  begin
    while received < TRIALS loop
      wait until rising_edge(clk);
      if out_valid = '1' then
        index := to_integer(out_tag);
        assert index = received report "result out of order" severity error;
        assert product = to_signed(sent_a(index) * sent_b(index), product'length)
          report integer'image(sent_a(index)) & " * " & integer'image(sent_b(index))
               & " gave " & integer'image(to_integer(product)) severity error;
        received := received + 1;
      end if;
    end loop;
    finish;
  end process check;
end architecture sim;
