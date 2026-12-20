library ieee;
use ieee.std_logic_1164.all;

package eth_header_pkg is
  subtype mac_t is std_ulogic_vector(47 downto 0);
  type header_t is record
    dst_mac   : mac_t;
    src_mac   : mac_t;
    ethertype : std_ulogic_vector(15 downto 0);
    vlan      : std_ulogic_vector(11 downto 0);
    src_mac   : mac_t;
  end record;
  constant EMPTY_HEADER : header_t := (
    dst_mac   => (others => '0'),
    src_mac   => (others => '0'),
    ethertype => x"0800",
    vlan      => (others => '0')
  );
  function is_broadcast(h : header_t) return boolean;
end package eth_header_pkg;

package body eth_header_pkg is
  function is_broadcast(h : header_t) return boolean is
  begin
    return h.dst_mac = x"FFFFFFFFFFFF";
  end function;
end package body eth_header_pkg;
