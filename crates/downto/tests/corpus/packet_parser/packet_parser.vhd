library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
library net_lib;
use net_lib.net_pkg.all;

-- Byte-serial header parser for Ethernet II with optional VLAN tag and IPv4/UDP.
entity packet_parser is
  generic (MAX_HEADER : positive := 64);
  port (
    clk      : in  std_ulogic;
    rst      : in  std_ulogic;
    data     : in  octet_t;
    valid    : in  std_ulogic;
    last     : in  std_ulogic;
    eth      : out eth_header_t;
    ip       : out ip_header_t;
    ports    : out port_pair_t;
    done     : out std_ulogic;
    accepted : out std_ulogic
  );
end entity packet_parser;

architecture rtl of packet_parser is
  type state_t is (S_ETH, S_IP, S_L4, S_PAYLOAD, S_DROP);
  signal state  : state_t;
  signal buf    : octets_t(0 to MAX_HEADER - 1);
  signal count  : natural range 0 to MAX_HEADER;
  signal l2_len : natural range ETH_HEADER_BYTES to ETH_HEADER_BYTES + VLAN_TAG_BYTES;
  signal l3_len : natural range 0 to 60;

  alias dst_bytes  : octets_t(0 to 5) is buf(0 to 5);
  alias src_bytes  : octets_t(0 to 5) is buf(6 to 11);
  alias type_hi    : octet_t is buf(12);
  alias type_lo    : octet_t is buf(13);

  function field(b : octets_t; first, bytes : natural) return natural is
    variable v : natural := 0;
  begin
    for i in first to first + bytes - 1 loop
      v := v * 256 + to_integer(unsigned(b(i)));
    end loop;
    return v;
  end function;
begin
  process (clk) is
    variable code : natural;
    variable at   : natural;
  begin
    if rising_edge(clk) then
      done <= '0';
      if rst = '1' then
        state    <= S_ETH;
        count    <= 0;
        accepted <= '0';
        l2_len   <= ETH_HEADER_BYTES;
      elsif valid = '1' then
        if count < MAX_HEADER then
          buf(count) <= data;
          count      <= count + 1;
        end if;
        case state is
          when S_ETH =>
            if count = ETH_HEADER_BYTES - 1 then
              code := to_integer(unsigned(std_ulogic_vector'(type_hi & data)));
              eth.dst <= to_mac(dst_bytes);
              eth.src <= to_mac(src_bytes);
              eth.ethertype <= classify(code);
              eth.tagged <= classify(code) = ETH_VLAN;
              case ethertype_t'(classify(code)) is
                when ETH_VLAN => l2_len <= ETH_HEADER_BYTES + VLAN_TAG_BYTES;
                when ETH_IPV4 => state <= S_IP;
                when others   => state <= S_DROP;
              end case;
            elsif count = ETH_HEADER_BYTES + VLAN_TAG_BYTES - 1 and l2_len > ETH_HEADER_BYTES then
              eth.vlan_id <= field(buf, 14, 2) mod 4096;
              code := to_integer(unsigned(std_ulogic_vector'(buf(16) & data)));
              eth.ethertype <= classify(code);
              state <= S_IP when classify(code) = ETH_IPV4 else S_DROP;
            end if;
          when S_IP =>
            at := count - l2_len;
            if at = 0 then
              l3_len <= 4 * to_integer(unsigned(data(3 downto 0)));
            elsif at = IPV4_MIN_BYTES - 1 then
              ip.version  <= to_integer(unsigned(buf(l2_len)(7 downto 4)));
              ip.ihl      <= to_integer(unsigned(buf(l2_len)(3 downto 0)));
              ip.length   <= field(buf, l2_len + 2, 2);
              ip.ttl      <= field(buf, l2_len + 8, 1);
              ip.protocol <= classify(field(buf, l2_len + 9, 1));
              ip.src      <= buf(l2_len + 12) & buf(l2_len + 13) & buf(l2_len + 14) & buf(l2_len + 15);
              ip.dst      <= buf(l2_len + 16) & buf(l2_len + 17) & buf(l2_len + 18) & data;
            elsif at = l3_len - 1 and at >= IPV4_MIN_BYTES then
              null;
            end if;
            if at = maximum(l3_len, IPV4_MIN_BYTES) - 1 and at > 0 then
              ip.checksum_ok <= ones_complement_sum(buf(l2_len to l2_len + at - 1) & data) = x"FFFF";
              state <= S_L4;
            end if;
          when S_L4 =>
            at := count - l2_len - maximum(l3_len, IPV4_MIN_BYTES);
            if at = 3 then
              ports <= (src_port => field(buf, count - 3, 2),
                        dst_port => to_integer(unsigned(std_ulogic_vector'(buf(count - 1) & data))));
              accepted <= '1';
              state <= S_PAYLOAD;
            end if;
          when S_PAYLOAD | S_DROP =>
            null;
        end case;
        if last = '1' then
          done  <= '1';
          state <= S_ETH;
          count <= 0;
          l2_len <= ETH_HEADER_BYTES;
        end if;
      end if;
    end if;
  end process;
end architecture rtl;
