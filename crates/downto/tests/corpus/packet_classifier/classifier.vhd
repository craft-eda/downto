-- Classifies parsed headers twice, once through the matching case function
-- and once through concurrent matching selected assignments, and keeps
-- per-class counters.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.classify_pkg.all;

entity classifier is
  generic (VLAN_FILTER : natural := 0);  -- 0 accepts every VLAN
  port (
    clk, rst     : in  std_ulogic;
    hdr          : in  header_t;
    hdr_valid    : in  std_ulogic;
    class        : out class_t;
    prio         : out prio_t;
    well_known   : out std_ulogic;
    out_valid    : out std_ulogic;
    counts       : out class_counts_t;
    disagreement : out std_ulogic);
end entity classifier;

architecture rtl of classifier is
  type l3_class_t is (l3_arp, l3_ipv6, l3_icmp, l3_tcp, l3_udp, l3_other);

  signal l3_class   : l3_class_t;
  signal tcp_port   : class_t;
  signal udp_port   : class_t;
  signal by_select  : class_t;
  signal ef_marked  : std_ulogic;
  signal vlan_ok    : boolean;
  signal tally      : class_counts_t := (others => 0);
begin
  with l3_key(hdr) select? l3_class <=
    l3_arp   when K_ARP,
    l3_ipv6  when K_IPV6,
    l3_icmp  when K_ICMP,
    l3_tcp   when K_TCP,
    l3_udp   when K_UDP,
    l3_other when others;

  with hdr.dst_port select? tcp_port <=
    c_http          when x"0050" | x"1F90",
    c_ssh           when x"0016",
    c_tcp_ephemeral when "11--------------",
    c_tcp_other     when others;

  with hdr.dst_port select? udp_port <=
    c_dns       when x"0035",
    c_dhcp      when "0000000001000---",
    c_udp_other when others;

  with l3_class select by_select <=
    c_arp    when l3_arp,
    c_ipv6   when l3_ipv6,
    c_icmp   when l3_icmp,
    tcp_port when l3_tcp,
    udp_port when l3_udp,
    c_other  when l3_other;

  -- Expedited forwarding code point, matched bit by bit.
  ef_marked <= hdr.dscp ?= "101110";

  vlan_ok <= VLAN_FILTER = 0 or hdr.vlan = '0'
             or to_integer(hdr.vlan_id) = VLAN_FILTER;

  decide : process (clk) is
    variable c : class_t;
  begin
    if rising_edge(clk) then
      out_valid    <= '0';
      disagreement <= '0';
      if rst = '1' then
        tally <= (others => 0);
      elsif hdr_valid = '1' then
        c := classify(hdr) when vlan_ok else c_other;
        if vlan_ok and c /= by_select then
          disagreement <= '1';
        end if;
        class      <= c;
        prio       <= 3 when ef_marked = '1' else dscp_priority(hdr.dscp);
        well_known <= is_well_known(hdr.dst_port) and (hdr.proto ?= PROTO_TCP or hdr.proto ?= PROTO_UDP);
        out_valid  <= '1';
        tally(c)   <= tally(c) + 1;
      end if;
    end if;
  end process decide;

  counts <= tally;
end architecture rtl;
