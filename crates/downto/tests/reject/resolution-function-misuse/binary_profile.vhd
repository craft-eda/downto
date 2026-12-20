package wired_pkg is
  type bit_list is array (natural range <>) of bit;
  function and2(a, b : bit) return bit;
  function and_all(drivers : bit_list) return bit;
  subtype wired_and_bit is and2 bit;
end package wired_pkg;

package body wired_pkg is
  function and2(a, b : bit) return bit is
  begin
    return a and b;
  end function;

  function and_all(drivers : bit_list) return bit is
    variable result : bit := '1';
  begin
    for i in drivers'range loop
      result := and2(result, drivers(i));
    end loop;
    return result;
  end function;
end package body wired_pkg;

use work.wired_pkg.all;

entity open_drain_irq is
  port (irq_a, irq_b : in bit; irq_n : out bit);
end entity open_drain_irq;

architecture rtl of open_drain_irq is
  signal line_n : wired_and_bit;
begin
  line_n <= not irq_a;
  line_n <= not irq_b;
  irq_n  <= line_n;
end architecture rtl;
