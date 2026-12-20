library ieee;
use ieee.std_logic_1164.all;

package bfm_pkg is
  procedure drive(signal bus_out : out std_ulogic_vector; value : std_ulogic_vector);
  procedure drive(signal bus_out : out std_ulogic_vector; value : natural);
  procedure drive(signal bus_out : out std_ulogic_vector; word : std_ulogic_vector);
end package bfm_pkg;

package body bfm_pkg is
  procedure drive(signal bus_out : out std_ulogic_vector; value : std_ulogic_vector) is
  begin
    bus_out <= value;
  end procedure;

  procedure drive(signal bus_out : out std_ulogic_vector; value : natural) is
    variable v : std_ulogic_vector(bus_out'length - 1 downto 0);
    variable n : natural := value;
  begin
    for i in 0 to v'high loop
      v(i) := '1' when n mod 2 = 1 else '0';
      n := n / 2;
    end loop;
    bus_out <= v;
  end procedure;
end package body bfm_pkg;
