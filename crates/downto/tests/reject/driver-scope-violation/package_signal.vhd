library ieee;
use ieee.std_logic_1164.all;

package irq_bus is
  signal irq_line : std_ulogic := '0';
  procedure raise(signal line : out std_ulogic);
  procedure lower(signal line : out std_ulogic);
end package irq_bus;

package body irq_bus is
  procedure raise(signal line : out std_ulogic) is
  begin
    irq_line <= '1';
  end procedure;

  procedure lower(signal line : out std_ulogic) is
  begin
    line <= '0';
  end procedure;
end package body irq_bus;

library ieee;
use ieee.std_logic_1164.all;
use work.irq_bus.all;

entity irq_source is
  port (fault : in std_ulogic);
end entity irq_source;
