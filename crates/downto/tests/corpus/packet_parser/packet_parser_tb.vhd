library ieee;
use ieee.std_logic_1164.all;
use std.env.finish;
library net_lib;
use net_lib.net_pkg.all;

entity packet_parser_tb is
end entity packet_parser_tb;

architecture sim of packet_parser_tb is
  -- An ARP request, which is not parsed beyond the Ethernet header.
  constant ARP_FRAME : octets_t := (
    x"FF", x"FF", x"FF", x"FF", x"FF", x"FF",
    x"02", x"00", x"5E", x"10", x"00", x"02",
    x"08", x"06",
    x"00", x"01", x"08", x"00", x"06", x"04", x"00", x"01",
    x"02", x"00", x"5E", x"10", x"00", x"02", x"C0", x"A8", x"00", x"02",
    x"00", x"00", x"00", x"00", x"00", x"00", x"C0", x"A8", x"00", x"01");

  -- A DNS query over UDP in VLAN 42. The IPv4 header checksum 9C6E was
  -- worked out by hand: the header words sum to 2638F, folded 6391,
  -- complemented 9C6E.
  constant UDP_FRAME : octets_t := (
    x"FF", x"FF", x"FF", x"FF", x"FF", x"FF",
    x"02", x"00", x"5E", x"10", x"00", x"01",
    x"81", x"00", x"00", x"2A",
    x"08", x"00",
    x"45", x"00", x"00", x"20", x"1C", x"46", x"40", x"00",
    x"40", x"11", x"9C", x"6E",
    x"C0", x"A8", x"00", x"01",
    x"C0", x"A8", x"00", x"C7",
    x"30", x"39", x"00", x"35",
    x"00", x"0C", x"00", x"00",
    x"DE", x"AD", x"BE", x"EF");

  -- An untagged TCP segment whose header checksum is wrong.
  constant TCP_FRAME : octets_t := (
    x"02", x"00", x"5E", x"10", x"00", x"01",
    x"02", x"00", x"5E", x"10", x"00", x"02",
    x"08", x"00",
    x"45", x"00", x"00", x"28", x"00", x"01", x"00", x"00",
    x"07", x"06", x"00", x"00",
    x"0A", x"00", x"00", x"01",
    x"0A", x"00", x"00", x"02",
    x"00", x"50", x"C3", x"50",
    x"00", x"00", x"00", x"00", x"00", x"00", x"00", x"00",
    x"50", x"02", x"20", x"00", x"00", x"00", x"00", x"00");

  signal clk   : std_ulogic := '0';
  signal rst   : std_ulogic := '1';
  signal data  : octet_t;
  signal valid : std_ulogic := '0';
  signal last  : std_ulogic := '0';
  signal eth   : eth_header_t;
  signal ip    : ip_header_t;
  signal ports : port_pair_t;
  signal done, accepted : std_ulogic;
  signal running : boolean := true;
begin
  clk <= not clk after 5 ns when running;

  dut : entity work.packet_parser
    port map (clk, rst, data, valid, last, eth, ip, ports, done, accepted);

  process is
    procedure send(frame : octets_t) is
    begin
      for i in frame'range loop
        data  <= frame(i);
        valid <= '1';
        last  <= '1' when i = frame'high else '0';
        wait until rising_edge(clk);
      end loop;
      valid <= '0';
      last  <= '0';
      wait until falling_edge(clk);
      assert done = '1' report "no done pulse after the last byte" severity error;
    end procedure;
  begin
    wait until rising_edge(clk);
    rst <= '0';

    send(ARP_FRAME);
    assert eth.ethertype = ETH_ARP and not eth.tagged
      report "arp: " & ethertype_t'image(eth.ethertype) severity error;
    assert eth.dst = x"FFFF_FFFF_FFFF" and eth.src = x"0200_5E10_0002"
      report "arp: addresses" severity error;
    assert accepted = '0' report "arp frame accepted" severity error;

    send(UDP_FRAME);
    assert eth.tagged and eth.vlan_id = 42 report "vlan not decoded" severity error;
    assert eth.ethertype = ETH_IPV4
      report "udp: " & ethertype_t'image(eth.ethertype) severity error;
    assert eth.dst = x"FFFF_FFFF_FFFF" and eth.src = x"0200_5E10_0001"
      report "udp: addresses" severity error;
    assert ip.version = 4 and ip.ihl = 5 and ip.length = 32 and ip.ttl = 64
      report "udp: ip header fields" severity error;
    assert ip.src = x"C0A8_0001" and ip.dst = x"C0A8_00C7"
      report "udp: ip addresses " & to_hstring(ip.src) & " " & to_hstring(ip.dst) severity error;
    assert ip.checksum_ok report "udp: valid header checksum rejected" severity error;
    assert ip.protocol = PROTO_UDP and ports.src_port = 12345 and ports.dst_port = 53
      report "udp/dns not decoded: " & protocol_t'image(ip.protocol) severity error;
    assert accepted = '1' report "udp frame not accepted" severity error;

    send(TCP_FRAME);
    assert not eth.tagged and eth.ethertype = ETH_IPV4
      report "tcp: ethernet header" severity error;
    assert ip.length = 40 and ip.ttl = 7 and ip.protocol = PROTO_TCP
      report "tcp: ip header fields" severity error;
    assert ip.src = x"0A00_0001" and ip.dst = x"0A00_0002"
      report "tcp: ip addresses" severity error;
    assert not ip.checksum_ok report "tcp: bad header checksum accepted" severity error;
    assert ports.src_port = 80 and ports.dst_port = 50000
      report "tcp: ports " & integer'image(ports.src_port) & " " & integer'image(ports.dst_port)
      severity error;

    report "packet_parser: PASS";
    running <= false;
    finish;
  end process;
end architecture sim;
