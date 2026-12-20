library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package uart_pkg is
  type parity_t is (NONE, EVEN, ODD, MARK, SPACE);
  type stop_bits_t is (ONE, TWO);

  function divisor(clock_hz : positive; baud : positive) return positive;
  function frame_bits(data_bits : positive; parity : parity_t; stop : stop_bits_t) return positive;
  function parity_bit(data : std_ulogic_vector; parity : parity_t) return std_ulogic;
  function counter_width(limit : positive) return natural;
end package uart_pkg;

package body uart_pkg is
  function divisor(clock_hz : positive; baud : positive) return positive is
    constant d : natural := (clock_hz + baud / 2) / baud;
  begin
    assert d >= 4
      report "clock " & integer'image(clock_hz) & " Hz too slow for " & integer'image(baud) & " baud"
      severity failure;
    return d;
  end function;

  function frame_bits(data_bits : positive; parity : parity_t; stop : stop_bits_t) return positive is
    variable n : positive := 1 + data_bits;
  begin
    if parity /= NONE then
      n := n + 1;
    end if;
    n := n + stop_bits_t'pos(stop) + 1;
    return n;
  end function;

  function parity_bit(data : std_ulogic_vector; parity : parity_t) return std_ulogic is
  begin
    case parity is
      when EVEN  => return xor data;
      when ODD   => return not (xor data);
      when MARK  => return '1';
      when SPACE => return '0';
      when NONE  => return '-';
    end case;
  end function;

  function counter_width(limit : positive) return natural is
    variable w : natural := 0;
  begin
    while 2 ** w <= limit loop
      w := w + 1;
    end loop;
    return w;
  end function;
end package body uart_pkg;
