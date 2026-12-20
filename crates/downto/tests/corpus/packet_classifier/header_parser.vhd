-- Extracts the classifier header fields from an Ethernet frame presented one
-- byte per cycle. Handles one optional VLAN tag, IPv4 with options and IPv6
-- without extension headers.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.classify_pkg.all;

entity header_parser is
  port (
    clk, rst  : in  std_ulogic;
    in_valid  : in  std_ulogic;
    in_data   : in  byte_t;
    in_last   : in  std_ulogic;
    hdr       : out header_t;
    hdr_valid : out std_ulogic);
end entity header_parser;

architecture rtl of header_parser is
  type l3_kind_t is (none, ipv4, ipv6);
begin
  parse : process (clk) is
    variable index   : natural range 0 to 2047 := 0;
    variable l3      : natural range 0 to 2047 := 14;   -- first byte of the L3 header
    variable l4      : natural range 0 to 4095 := 2047; -- first byte of the L4 header
    variable kind    : l3_kind_t := none;
    variable current : header_t := EMPTY_HEADER;
    variable tag     : ethertype_t;
  begin
    if rising_edge(clk) then
      hdr_valid <= '0';
      if rst = '1' then
        index   := 0;
        current := EMPTY_HEADER;
      elsif in_valid = '1' then
        if index = 0 then
          current := EMPTY_HEADER;
          l3      := 14;
          l4      := 2047;
          kind    := none;
        end if;
        -- Ethernet and VLAN.
        if index = 12 then
          tag(15 downto 8) := in_data;
        elsif index = 13 then
          tag(7 downto 0) := in_data;
          current.ethertype := tag;
          if tag = ETH_VLAN then
            current.vlan := '1';
            l3 := 18;
          end if;
        elsif current.vlan = '1' and index = 14 then
          current.vlan_id(11 downto 8) := unsigned(in_data(3 downto 0));
        elsif current.vlan = '1' and index = 15 then
          current.vlan_id(7 downto 0) := unsigned(in_data);
        elsif current.vlan = '1' and index = 16 then
          current.ethertype(15 downto 8) := in_data;
        elsif current.vlan = '1' and index = 17 then
          current.ethertype(7 downto 0) := in_data;
        end if;
        -- Network layer.
        if index = l3 then
          if current.ethertype = ETH_IPV4 and in_data(7 downto 4) = x"4" then
            kind := ipv4;
            l4   := l3 + 4 * to_integer(unsigned(in_data(3 downto 0)));
          elsif current.ethertype = ETH_IPV6 and in_data(7 downto 4) = x"6" then
            kind := ipv6;
            l4   := l3 + 40;
            current.dscp(5 downto 2) := in_data(3 downto 0);
          end if;
        elsif index = l3 + 1 then
          case kind is
            when ipv4 => current.dscp := in_data(7 downto 2);
            when ipv6 => current.dscp(1 downto 0) := in_data(7 downto 6);
            when none => null;
          end case;
        elsif index = l3 + 6 and kind = ipv6 then
          current.proto := in_data;
        elsif index = l3 + 9 and kind = ipv4 then
          current.proto := in_data;
        end if;
        -- Transport layer destination port.
        if kind /= none and index = l4 + 2 then
          current.dst_port(15 downto 8) := in_data;
        elsif kind /= none and index = l4 + 3 then
          current.dst_port(7 downto 0) := in_data;
        end if;
        if in_last = '1' then
          current.length := index + 1;
          hdr       <= current;
          hdr_valid <= '1';
          index     := 0;
        elsif index < 2047 then
          index := index + 1;
        end if;
      end if;
    end if;
  end process parse;
end architecture rtl;
