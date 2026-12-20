package uart_cfg is
  type parity_t is (NONE, EVEN, ODD, MARK, SPACE);
  function frame_bits(data_bits : positive; parity : parity_t; stop_bits : positive) return positive;
end package uart_cfg;

package body uart_cfg is
  function frame_bits(data_bits : positive; parity : parity_t; stop_bits : positive) return positive is
    variable extra : natural;
  begin
    case parity is
      when NONE        => extra := 0;
      when EVEN | ODD  => extra := 1;
      when MARK        => extra := 1;
    end case;
    return 1 + data_bits + extra + stop_bits;
  end function;
end package body uart_cfg;

use work.uart_cfg.all;

entity uart_frame is
  generic (PARITY : parity_t := EVEN);
end entity uart_frame;

architecture rtl of uart_frame is
  constant BITS : positive := frame_bits(8, PARITY, 1);
  signal shreg  : bit_vector(BITS - 1 downto 0);
begin
end architecture rtl;
