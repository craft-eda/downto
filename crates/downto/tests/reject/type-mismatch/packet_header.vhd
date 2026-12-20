library ieee;
use ieee.std_logic_1164.all;

package packet_pkg is
  type header_t is record
    kind   : std_ulogic_vector(3 downto 0);
    length : natural range 0 to 1500;
    data   : std_ulogic_vector(7 downto 0);
  end record;

  function default_header(kind : std_ulogic_vector(3 downto 0)) return header_t;
end package packet_pkg;

package body packet_pkg is
  function default_header(kind : std_ulogic_vector(3 downto 0)) return header_t is
    variable h : header_t;
  begin
    h.kind   := kind;
    h.length := 64;
    h.data   := 5;
    return h;
  end function;
end package body packet_pkg;
