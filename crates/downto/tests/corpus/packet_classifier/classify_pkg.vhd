-- Header fields and traffic classes for a small L2/L3/L4 packet classifier.
-- Rules are written as matching (don't care) patterns.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package classify_pkg is
  subtype byte_t is std_ulogic_vector(7 downto 0);
  subtype ethertype_t is std_ulogic_vector(15 downto 0);
  subtype port_t is std_ulogic_vector(15 downto 0);
  subtype dscp_t is std_ulogic_vector(5 downto 0);

  constant ETH_IPV4 : ethertype_t := x"0800";
  constant ETH_ARP  : ethertype_t := x"0806";
  constant ETH_VLAN : ethertype_t := x"8100";
  constant ETH_IPV6 : ethertype_t := x"86DD";

  constant PROTO_ICMP : byte_t := x"01";
  constant PROTO_TCP  : byte_t := x"06";
  constant PROTO_UDP  : byte_t := x"11";

  type header_t is record
    vlan      : std_ulogic;
    vlan_id   : unsigned(11 downto 0);
    ethertype : ethertype_t;
    dscp      : dscp_t;
    proto     : byte_t;
    dst_port  : port_t;
    length    : natural range 0 to 2047;
  end record header_t;

  constant EMPTY_HEADER : header_t := (
    vlan      => '0',
    vlan_id   => (others => '0'),
    ethertype => (others => '0'),
    dscp      => (others => '0'),
    proto     => (others => '0'),
    dst_port  => (others => '0'),
    length    => 0);

  type class_t is (c_other, c_arp, c_ipv6, c_icmp, c_dns, c_dhcp, c_udp_other,
                   c_http, c_ssh, c_tcp_ephemeral, c_tcp_other);

  type class_counts_t is array (class_t) of natural;

  subtype prio_t is natural range 0 to 3;

  -- Ethertype and protocol: the key of the outer match.
  subtype l3_key_t is std_ulogic_vector(23 downto 0);

  constant K_ARP  : l3_key_t := x"0806" & "--------";
  constant K_IPV6 : l3_key_t := x"86DD" & "--------";
  constant K_ICMP : l3_key_t := x"0800" & x"01";
  constant K_TCP  : l3_key_t := x"0800" & x"06";
  constant K_UDP  : l3_key_t := x"0800" & x"11";

  function l3_key (h : header_t) return l3_key_t;
  function classify (h : header_t) return class_t;
  function dscp_priority (d : dscp_t) return prio_t;
  function is_well_known (p : port_t) return std_ulogic;
end package classify_pkg;

package body classify_pkg is
  function l3_key (h : header_t) return l3_key_t is
  begin
    return h.ethertype & h.proto;
  end function l3_key;

  function tcp_class (p : port_t) return class_t is
  begin
    case? p is
      when x"0050" | x"1F90" => return c_http;
      when x"0016"           => return c_ssh;
      when "11--------------" => return c_tcp_ephemeral;
      when others            => return c_tcp_other;
    end case?;
  end function tcp_class;

  function udp_class (p : port_t) return class_t is
  begin
    case? p is
      when x"0035"            => return c_dns;
      when "0000000001000---" => return c_dhcp;  -- 64 to 71: BOOTP and DHCP
      when others             => return c_udp_other;
    end case?;
  end function udp_class;

  function classify (h : header_t) return class_t is
  begin
    case? l3_key(h) is
      when K_ARP  => return c_arp;
      when K_IPV6 => return c_ipv6;
      when K_ICMP => return c_icmp;
      when K_TCP  => return tcp_class(h.dst_port);
      when K_UDP  => return udp_class(h.dst_port);
      when others => return c_other;
    end case?;
  end function classify;

  function dscp_priority (d : dscp_t) return prio_t is
  begin
    case? d is
      when "101110" => return 3;          -- expedited forwarding
      when "100---" => return 2;          -- assured forwarding class 4
      when "11----" => return 3;          -- network control
      when "0-----" => return 0;
      when others   => return 1;
    end case?;
  end function dscp_priority;

  function is_well_known (p : port_t) return std_ulogic is
  begin
    return unsigned(p) ?< to_unsigned(1024, 16);
  end function is_well_known;
end package body classify_pkg;
