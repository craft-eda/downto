package level_pkg is
  type level_array is array (natural range <>) of bit;
  function count_high(drivers : level_array) return natural;
  function any_high(drivers : level_array) return bit;
  subtype shared_level is count_high bit;
end package level_pkg;

package body level_pkg is
  function count_high(drivers : level_array) return natural is
    variable n : natural := 0;
  begin
    for i in drivers'range loop
      if drivers(i) = '1' then
        n := n + 1;
      end if;
    end loop;
    return n;
  end function;

  function any_high(drivers : level_array) return bit is
  begin
    if count_high(drivers) > 0 then
      return '1';
    end if;
    return '0';
  end function;
end package body level_pkg;

use work.level_pkg.all;

entity wake_line is
  port (usb_wake, eth_wake : in bit; wake : out bit);
end entity wake_line;

architecture rtl of wake_line is
  signal pin : shared_level;
begin
  pin <= usb_wake;
  pin <= eth_wake;
  wake <= pin;
end architecture rtl;
