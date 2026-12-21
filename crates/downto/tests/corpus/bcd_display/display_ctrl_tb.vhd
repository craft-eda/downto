library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.display_pkg.all;

entity display_ctrl_tb is
  generic (WIDTH : positive := 10);
end entity display_ctrl_tb;

architecture sim of display_ctrl_tb is
  constant DIGITS : positive := decimal_digits(WIDTH);
  signal clk       : std_ulogic := '0';
  signal rst       : std_ulogic := '1';
  signal value     : unsigned(WIDTH - 1 downto 0) := (others => '0');
  signal show_text : std_ulogic := '0';
  signal anodes    : std_ulogic_vector(DIGITS - 1 downto 0);
  signal segments  : segments_t;
  signal stop      : boolean := false;

  function expected_text(n : natural) return string is
  begin
    return right_justify(integer'image(n), DIGITS);
  end function;
begin
  assert decimal_digits(4) = 2 and decimal_digits(10) = 4 and decimal_digits(14) = 5 severity failure;
  assert to_bcd(to_unsigned(255, 8), 3) = x"255" severity failure;
  assert to_glyph('7') = '7' and to_glyph('b') = 'b' and to_glyph('?') = '-' severity failure;

  clk <= not clk after 10 ns when not stop;

  dut : entity work.display_ctrl
    generic map (WIDTH => WIDTH, CLK_HZ => 1_000_000, REFRESH_HZ => 100_000, BANNER => "Err")
    port map (clk, rst, value, show_text, anodes, segments);

  check : process is
    constant SAMPLES : integer_vector := (0, 7, 42, 2 ** WIDTH - 1);
    variable text : string(1 to DIGITS);
    variable seen : std_ulogic_vector(DIGITS - 1 downto 0);
    variable pos  : natural;
  begin
    wait until rising_edge(clk);
    rst <= '0';
    for s in SAMPLES'range loop
      value <= to_unsigned(SAMPLES(s), WIDTH);
      text := expected_text(SAMPLES(s));
      seen := (others => '0');
      while seen /= (seen'range => '1') loop
        wait until falling_edge(clk);
        for a in anodes'range loop
          if anodes(a) = '1' then
            pos := DIGITS - a;
            assert segments = SEG_TABLE(to_glyph(text(pos)))
              report "digit " & integer'image(a) & " of " & text & " shows " & to_string(segments)
              severity error;
            seen(a) := '1';
          end if;
        end loop;
      end loop;
    end loop;
    show_text <= '1';
    wait for 1 us;
    stop <= true;
    -- The clock stops after its pending edge.
    wait for 20 ns;
    report "bcd_display: PASS";
    std.env.finish;
  end process check;
end architecture sim;
