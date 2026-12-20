-- Builds Ethernet frames, streams them through the parser and the
-- classifier and compares against an independent if/elsif reference.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use ieee.math_real.all;

library pkt_lib;
use pkt_lib.classify_pkg.all;

entity classifier_tb is
  generic (
    VLAN_FILTER   : natural  := 0;
    RANDOM_FRAMES : natural  := 40;
    SEED          : positive := 17);
end entity classifier_tb;

architecture sim of classifier_tb is
  constant PERIOD : time := 8 ns;

  type byte_array_t is array (natural range <>) of byte_t;

  type case_t is record
    vlan      : natural range 0 to 4095;
    ethertype : ethertype_t;
    dscp      : dscp_t;
    proto     : byte_t;
    dst_port  : natural range 0 to 65535;
    ihl       : natural range 5 to 15;
  end record case_t;

  type case_list_t is array (positive range <>) of case_t;

  constant DIRECTED : case_list_t := (
    (0, ETH_IPV4, "101110", PROTO_TCP, 80, 5),
    (0, ETH_IPV4, "000000", PROTO_TCP, 8080, 5),
    (0, ETH_IPV4, "100010", PROTO_TCP, 22, 7),
    (0, ETH_IPV4, "001010", PROTO_TCP, 50000, 5),
    (0, ETH_IPV4, "110000", PROTO_TCP, 443, 6),
    (0, ETH_IPV4, "000000", PROTO_UDP, 53, 5),
    (0, ETH_IPV4, "000000", PROTO_UDP, 67, 5),
    (0, ETH_IPV4, "101000", PROTO_UDP, 5004, 5),
    (0, ETH_IPV4, "000000", PROTO_ICMP, 0, 5),
    (0, ETH_ARP, "000000", x"00", 0, 5),
    (0, ETH_IPV6, "101110", PROTO_TCP, 80, 5),
    (0, x"88B5", "000000", x"00", 0, 5),
    (5, ETH_IPV4, "100100", PROTO_TCP, 80, 5),
    (9, ETH_IPV4, "000000", PROTO_UDP, 53, 5),
    (5, ETH_IPV6, "011000", PROTO_UDP, 53, 5),
    (vlan => 300, ethertype => ETH_ARP, dscp => (others => '0'), proto => x"00",
     dst_port => 0, ihl => 5));

  -- Choices for random frames.
  type ethertype_list_t is array (natural range <>) of ethertype_t;
  type byte_list_t is array (natural range <>) of byte_t;
  type port_list_t is array (natural range <>) of natural range 0 to 65535;

  constant RANDOM_ETHERTYPES : ethertype_list_t := (ETH_IPV4, ETH_IPV4, ETH_IPV4, ETH_IPV6, ETH_ARP, x"0842");
  constant RANDOM_PROTOS     : byte_list_t      := (PROTO_TCP, PROTO_UDP, PROTO_ICMP, x"2F");
  constant RANDOM_PORTS      : port_list_t      := (22, 53, 64, 68, 71, 72, 80, 443, 1023, 1024, 8080, 49151, 49152, 65535);
  constant RANDOM_VLANS      : port_list_t      := (0, 0, 5, 9, 4095);

  signal clk          : std_ulogic := '0';
  signal rst          : std_ulogic := '1';
  signal in_valid     : std_ulogic := '0';
  signal in_last      : std_ulogic := '0';
  signal in_data      : byte_t     := (others => '0');
  signal hdr          : header_t;
  signal hdr_valid    : std_ulogic;
  signal class        : class_t;
  signal prio         : prio_t;
  signal well_known   : std_ulogic;
  signal out_valid    : std_ulogic;
  signal counts       : class_counts_t;
  signal disagreement : std_ulogic;
  signal done         : boolean := false;

  function is_ip (c : case_t) return boolean is
  begin
    return c.ethertype = ETH_IPV4 or c.ethertype = ETH_IPV6;
  end function is_ip;

  function l3_length (c : case_t) return natural is
  begin
    if c.ethertype = ETH_IPV4 then
      return 4 * c.ihl;
    elsif c.ethertype = ETH_IPV6 then
      return 40;
    else
      return 28;
    end if;
  end function l3_length;

  function l3_offset (c : case_t) return natural is
  begin
    return 14 + 4 * boolean'pos(c.vlan /= 0);
  end function l3_offset;

  function make_frame (c : case_t; payload : natural) return byte_array_t is
    constant L3  : natural := l3_offset(c);
    constant L4  : natural := L3 + l3_length(c);
    variable f   : byte_array_t(0 to L4 + 8 + payload - 1) := (others => x"00");
    variable vid : std_ulogic_vector(11 downto 0);
    variable p   : std_ulogic_vector(15 downto 0);
  begin
    vid := std_ulogic_vector(to_unsigned(c.vlan, 12));
    p   := std_ulogic_vector(to_unsigned(c.dst_port, 16));
    f(0 to 5)  := (others => x"FF");
    f(6 to 11) := (x"02", x"00", x"5E", x"10", x"20", x"30");
    if c.vlan /= 0 then
      f(12 to 13) := (x"81", x"00");
      f(14)       := x"0" & vid(11 downto 8);
      f(15)       := vid(7 downto 0);
    end if;
    f(L3 - 2 to L3 - 1) := (c.ethertype(15 downto 8), c.ethertype(7 downto 0));
    if c.ethertype = ETH_IPV4 then
      f(L3)     := x"4" & std_ulogic_vector(to_unsigned(c.ihl, 4));
      f(L3 + 1) := c.dscp & "00";
      f(L3 + 8) := x"40";
      f(L3 + 9) := c.proto;
    elsif c.ethertype = ETH_IPV6 then
      f(L3)     := x"6" & c.dscp(5 downto 2);
      f(L3 + 1) := c.dscp(1 downto 0) & "000000";
      f(L3 + 6) := c.proto;
      f(L3 + 7) := x"40";
    end if;
    if is_ip(c) then
      f(L4 to L4 + 3) := (x"C0", x"01", p(15 downto 8), p(7 downto 0));
    end if;
    for i in L4 + 8 to f'high loop
      f(i) := std_ulogic_vector(to_unsigned(i mod 251, 8));
    end loop;
    return f;
  end function make_frame;

  function expected_class (c : case_t) return class_t is
  begin
    if VLAN_FILTER /= 0 and c.vlan /= 0 and c.vlan /= VLAN_FILTER then
      return c_other;
    elsif c.ethertype = ETH_ARP then
      return c_arp;
    elsif c.ethertype = ETH_IPV6 then
      return c_ipv6;
    elsif c.ethertype /= ETH_IPV4 then
      return c_other;
    elsif c.proto = PROTO_ICMP then
      return c_icmp;
    elsif c.proto = PROTO_TCP then
      if c.dst_port = 80 or c.dst_port = 8080 then
        return c_http;
      elsif c.dst_port = 22 then
        return c_ssh;
      elsif c.dst_port >= 49152 then
        return c_tcp_ephemeral;
      else
        return c_tcp_other;
      end if;
    elsif c.proto = PROTO_UDP then
      if c.dst_port = 53 then
        return c_dns;
      elsif c.dst_port >= 64 and c.dst_port <= 71 then
        return c_dhcp;
      else
        return c_udp_other;
      end if;
    end if;
    return c_other;
  end function expected_class;

  function expected_prio (c : case_t) return prio_t is
  begin
    if not is_ip(c) then
      return 0;
    elsif c.dscp = "101110" then
      return 3;
    elsif c.dscp(5 downto 3) = "100" then
      return 2;
    elsif c.dscp(5 downto 4) = "11" then
      return 3;
    elsif c.dscp(5) = '0' then
      return 0;
    end if;
    return 1;
  end function expected_prio;

  function expected_well_known (c : case_t) return std_ulogic is
  begin
    if is_ip(c) and (c.proto = PROTO_TCP or c.proto = PROTO_UDP) and c.dst_port < 1024 then
      return '1';
    end if;
    return '0';
  end function expected_well_known;
begin
  clk <= not clk after PERIOD / 2 when not done;

  parser : entity pkt_lib.header_parser
    port map (
      clk => clk, rst => rst, in_valid => in_valid, in_data => in_data,
      in_last => in_last, hdr => hdr, hdr_valid => hdr_valid);

  dut : entity pkt_lib.classifier
    generic map (VLAN_FILTER => VLAN_FILTER)
    port map (
      clk => clk, rst => rst, hdr => hdr, hdr_valid => hdr_valid,
      class => class, prio => prio, well_known => well_known,
      out_valid => out_valid, counts => counts, disagreement => disagreement);

  assert disagreement /= '1'
    report "matching case and matching select disagree" severity failure;

  stimulus : process is
    variable tally  : class_counts_t := (others => 0);
    variable s1, s2 : positive       := SEED;
    variable total  : natural        := 0;

    impure function pick (n : positive) return natural is
      variable r : real;
    begin
      uniform(s1, s2, r);
      return integer(trunc(r * real(n))) mod n;
    end function pick;

    procedure send (constant c : in case_t; constant payload : in natural) is
      constant FRAME : byte_array_t := make_frame(c, payload);
      variable want  : class_t;
    begin
      for i in FRAME'range loop
        in_valid <= '1';
        in_data  <= FRAME(i);
        in_last  <= '1' when i = FRAME'high else '0';
        wait until rising_edge(clk);
      end loop;
      in_valid <= '0';
      in_last  <= '0';
      wait until rising_edge(clk) and out_valid = '1' for 20 * PERIOD;
      assert out_valid = '1' report "no classification" severity failure;
      want := expected_class(c);
      assert class = want
        report "frame " & natural'image(total) & ": class " & class_t'image(class)
               & ", expected " & class_t'image(want)
        severity failure;
      assert prio = expected_prio(c)
        report "frame " & natural'image(total) & ": priority " & natural'image(prio)
        severity failure;
      assert well_known = expected_well_known(c)
        report "frame " & natural'image(total) & ": well-known flag" severity failure;
      assert hdr.length = FRAME'length
        report "frame length " & natural'image(hdr.length) severity failure;
      tally(want) := tally(want) + 1;
      total       := total + 1;
    end procedure send;

    variable c : case_t;
  begin
    wait for 3 * PERIOD;
    wait until falling_edge(clk);
    rst <= '0';
    wait until rising_edge(clk);
    for i in DIRECTED'range loop
      send(DIRECTED(i), payload => i mod 5);
    end loop;
    for i in 1 to RANDOM_FRAMES loop
      c := (vlan      => RANDOM_VLANS(pick(RANDOM_VLANS'length)),
            ethertype => RANDOM_ETHERTYPES(pick(RANDOM_ETHERTYPES'length)),
            dscp      => std_ulogic_vector(to_unsigned(pick(64), 6)),
            proto     => RANDOM_PROTOS(pick(RANDOM_PROTOS'length)),
            dst_port  => RANDOM_PORTS(pick(RANDOM_PORTS'length)),
            ihl       => 5 + pick(3));
      send(c, pick(12));
    end loop;
    wait until rising_edge(clk);
    for k in class_t loop
      assert counts(k) = tally(k)
        report "count of " & class_t'image(k) & " is " & natural'image(counts(k))
               & ", expected " & natural'image(tally(k))
        severity failure;
    end loop;
    report "classified " & natural'image(total) & " frames";
    report "packet_classifier: PASS";
    done <= true;
    std.env.finish;
  end process stimulus;
end architecture sim;
