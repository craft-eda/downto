library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package net_pkg is
  subtype octet_t is std_ulogic_vector(7 downto 0);
  type octets_t is array (natural range <>) of octet_t;
  subtype mac_t is std_ulogic_vector(47 downto 0);
  subtype ipv4_t is std_ulogic_vector(31 downto 0);

  type ethertype_t is (ETH_IPV4, ETH_ARP, ETH_VLAN, ETH_IPV6, ETH_LENGTH, ETH_OTHER);
  type protocol_t is (PROTO_ICMP, PROTO_TCP, PROTO_UDP, PROTO_OTHER);

  type eth_header_t is record
    dst, src  : mac_t;
    ethertype : ethertype_t;
    vlan_id   : natural range 0 to 4095;
    tagged    : boolean;
  end record;

  type ip_header_t is record
    version    : natural range 0 to 15;
    ihl        : natural range 0 to 15;
    length     : natural range 0 to 65535;
    ttl        : natural range 0 to 255;
    protocol   : protocol_t;
    src, dst   : ipv4_t;
    checksum_ok : boolean;
  end record;

  type port_pair_t is record
    src_port, dst_port : natural range 0 to 65535;
  end record;

  constant ETH_HEADER_BYTES : positive := 14;
  constant VLAN_TAG_BYTES   : positive := 4;
  constant IPV4_MIN_BYTES   : positive := 20;

  function classify(code : natural range 0 to 65535) return ethertype_t;
  function classify(code : natural range 0 to 255) return protocol_t;
  function ones_complement_sum(words : octets_t) return std_ulogic_vector;
  function to_mac(bytes : octets_t) return mac_t;
end package net_pkg;

package body net_pkg is
  function classify(code : natural range 0 to 65535) return ethertype_t is
  begin
    case code is
      when 0 to 1500        => return ETH_LENGTH;
      when 16#0800#         => return ETH_IPV4;
      when 16#0806#         => return ETH_ARP;
      when 16#8100# | 16#88A8# => return ETH_VLAN;
      when 16#86DD#         => return ETH_IPV6;
      when others           => return ETH_OTHER;
    end case;
  end function;

  function classify(code : natural range 0 to 255) return protocol_t is
  begin
    case code is
      when 1      => return PROTO_ICMP;
      when 6      => return PROTO_TCP;
      when 17     => return PROTO_UDP;
      when others => return PROTO_OTHER;
    end case;
  end function;

  function ones_complement_sum(words : octets_t) return std_ulogic_vector is
    variable sum : unsigned(31 downto 0) := (others => '0');
    variable i   : natural := words'low;
  begin
    while i < words'high loop
      sum := sum + unsigned(std_ulogic_vector'(words(i) & words(i + 1)));
      i := i + 2;
    end loop;
    while sum(31 downto 16) /= 0 loop
      sum := resize(sum(15 downto 0), 32) + resize(sum(31 downto 16), 32);
    end loop;
    return std_ulogic_vector(sum(15 downto 0));
  end function;

  function to_mac(bytes : octets_t) return mac_t is
    variable m : mac_t;
  begin
    for i in 0 to 5 loop
      m(47 - 8 * i downto 40 - 8 * i) := bytes(bytes'low + i);
    end loop;
    return m;
  end function;
end package body net_pkg;
