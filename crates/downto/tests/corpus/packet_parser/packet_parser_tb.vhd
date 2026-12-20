library ieee;
use ieee.std_logic_1164.all;
library net_lib;
use net_lib.net_pkg.all;

entity packet_parser_tb is
end entity packet_parser_tb;

architecture sim of packet_parser_tb is
  constant FRAME : octets_t := (
    x"FF", x"FF", x"FF", x"FF", x"FF", x"FF",
    x"02", x"00", x"5E", x"10", x"00", x"01",
    x"81", x"00", x"00", x"2A",
    x"08", x"00",
    x"45", x"00", x"00", x"20", x"1C", x"46", x"40", x"00",
    x"40", x"11", x"00", x"00",
    x"C0", x"A8", x"00", x"01",
    x"C0", x"A8", x"00", x"C7",
    x"30", x"39", x"00", x"35",
    x"00", x"0C", x"00", x"00",
    x"DE", x"AD", x"BE", x"EF");

  signal clk   : std_ulogic := '0';
  signal rst   : std_ulogic := '1';
  signal data  : octet_t;
  signal valid : std_ulogic := '0';
  signal last  : std_ulogic := '0';
  signal eth   : eth_header_t;
  signal ip    : ip_header_t;
  signal ports : port_pair_t;
  signal done, accepted : std_ulogic;
begin
  clk <= not clk after 5 ns;

  dut : entity work.packet_parser
    port map (clk, rst, data, valid, last, eth, ip, ports, done, accepted);

  process is
  begin
    wait until rising_edge(clk);
    rst <= '0';
    for i in FRAME'range loop
      data  <= FRAME(i);
      valid <= '1';
      last  <= '1' when i = FRAME'high else '0';
      wait until rising_edge(clk);
    end loop;
    valid <= '0';
    wait until rising_edge(clk);
    assert eth.tagged and eth.vlan_id = 42 report "vlan not decoded" severity error;
    assert ip.protocol = PROTO_UDP and ports.dst_port = 53
      report "udp/dns not decoded: " & protocol_t'image(ip.protocol) severity error;
    wait;
  end process;
end architecture sim;
