library ieee;
use ieee.std_logic_1164.all;

package pcie_tlp is
  type tlp_header is record
    fmt    : fmt_t;
    length : natural range 0 to 1023;
    tag    : std_ulogic_vector(7 downto 0);
  end record;
  type fmt_t is (MEM_READ, MEM_WRITE, COMPLETION);

  function needs_data(h : tlp_header) return boolean;
  function words(h : tlp_header) return natural;
end package pcie_tlp;

package body pcie_tlp is
  function needs_data(h : tlp_header) return boolean is
  begin
    return h.fmt = MEM_WRITE or (h.fmt = COMPLETION and h.length > 0);
  end function;

  function words(h : tlp_header) return natural is
  begin
    if needs_data(h) then
      return 3 + h.length;
    end if;
    return 3;
  end function;
end package body pcie_tlp;
