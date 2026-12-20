library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use std.env.finish;
use work.div_pkg.all;

entity divider_tb is
  generic (WIDTH : positive := 6);
end entity divider_tb;

architecture sim of divider_tb is
  constant LOW  : integer := -2 ** (WIDTH - 1);
  constant HIGH : integer := 2 ** (WIDTH - 1) - 1;
  constant STRIDE : positive := 2 ** maximum(WIDTH - 4, 0) + boolean'pos(WIDTH > 4);

  -- The reference function is exercised once during elaboration.
  constant SAMPLE : div_result := signed_divide(to_signed(-7, WIDTH), to_signed(2, WIDTH));

  signal clk      : std_ulogic := '0';
  signal rst      : std_ulogic := '1';
  signal start    : std_ulogic := '0';
  signal busy, done, by_zero : std_ulogic;
  signal dividend, divisor, quotient, remainder : signed(WIDTH - 1 downto 0);
begin
  assert SAMPLE.quotient = -3 and SAMPLE.remainder = -1 and not SAMPLE.by_zero
    report "reference divide disagrees with VHDL truncation" severity failure;

  clk <= not clk after 5 ns;

  dut : entity work.divider
    generic map (WIDTH => WIDTH)
    port map (clk, rst, start, dividend, divisor, busy, done, by_zero, quotient, remainder);

  sweep : process is
    variable checked : natural := 0;
    variable expect  : div_result(quotient(WIDTH - 1 downto 0), remainder(WIDTH - 1 downto 0));
  begin
    wait until falling_edge(clk);
    rst <= '0';
    outer : for n in LOW to HIGH loop
      next outer when n mod STRIDE /= 0 and n /= LOW;
      inner : for dv in LOW to HIGH loop
        next inner when dv mod STRIDE /= 0 and abs dv > 2;
        dividend <= to_signed(n, WIDTH);
        divisor  <= to_signed(dv, WIDTH);
        start <= '1';
        wait until falling_edge(clk);
        start <= '0';
        wait until done = '1';
        wait until falling_edge(clk);
        expect := signed_divide(to_signed(n, WIDTH), to_signed(dv, WIDTH));
        if dv = 0 then
          assert by_zero = '1' report "missed divide by zero" severity error;
          next inner;
        end if;
        assert quotient = expect.quotient and remainder = expect.remainder
          report integer'image(n) & " / " & integer'image(dv) & " = "
               & integer'image(to_integer(quotient)) & " r " & integer'image(to_integer(remainder))
          severity error;
        if n /= LOW or dv /= -1 then
          assert to_integer(quotient) = n / dv and to_integer(remainder) = n rem dv
            report "disagrees with predefined / and rem" severity error;
        end if;
        checked := checked + 1;
        exit outer when checked = 2_000;
      end loop inner;
    end loop outer;
    report "checked " & integer'image(checked) & " divisions";
    finish;
  end process sweep;
end architecture sim;
