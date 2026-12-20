library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package irq_pkg is
  type trigger_t is (level_high, level_low, edge_rise, edge_fall);
  type trigger_vector is array (natural range <>) of trigger_t;

  function index_bits(n : positive) return positive;
  procedure check_onehot(signal vec : in std_ulogic_vector; constant name : in string);
  procedure find_first(signal pending : in std_ulogic_vector;
                       signal index : out unsigned;
                       signal found : out std_ulogic);
end package irq_pkg;

package body irq_pkg is
  function index_bits(n : positive) return positive is
    variable bits : positive := 1;
  begin
    while 2 ** bits < n loop
      bits := bits + 1;
    end loop;
    return bits;
  end function;

  procedure check_onehot(signal vec : in std_ulogic_vector; constant name : in string) is
    variable ones : natural := 0;
  begin
    for i in vec'range loop
      ones := ones + 1 when vec(i) = '1' else ones;
    end loop;
    assert ones <= 1 report name & " is not one-hot" severity error;
  end procedure;

  procedure find_first(signal pending : in std_ulogic_vector;
                       signal index : out unsigned;
                       signal found : out std_ulogic) is
  begin
    found <= or pending;
    index <= (index'range => '0');
    for i in pending'reverse_range loop
      if pending(i) = '1' then
        index <= to_unsigned(i - pending'low, index'length);
        exit;
      end if;
    end loop;
  end procedure;
end package body irq_pkg;
