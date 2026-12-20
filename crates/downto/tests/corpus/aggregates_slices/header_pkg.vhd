library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package header_pkg is
  type kind_t is (data, ack, nack, control);
  subtype kind_bits_t is std_ulogic_vector(1 downto 0);
  type kind_codes_t is array (kind_t) of kind_bits_t;
  constant KIND_CODES : kind_codes_t := (data => "00", ack => "01", nack => "10", control => "11");

  type header_t is record
    version : unsigned(3 downto 0);
    kind    : kind_t;
    urgent  : std_ulogic;
    length  : unsigned(11 downto 0);
    tag     : std_ulogic_vector;
  end record;

  type lane_vector is array (natural range <>) of std_ulogic_vector(7 downto 0);
  type octet_vector is array (natural range <>) of std_ulogic_vector(7 downto 0);
  type route_table_t is array (0 to 3, 0 to 3) of natural range 0 to 3;

  constant ROUTES : route_table_t := (
    0 => (0, 1, 2, 3),
    1 => (others => 0),
    2 => (0 | 2 => 2, others => 1),
    3 => (3, 2, 1, 0));

  function header_bits(tag_bits : natural) return positive;
  function pack(h : header_t) return std_ulogic_vector;
  function unpack(v : std_ulogic_vector) return header_t;
  function to_lanes(v : std_ulogic_vector) return lane_vector;
  function decode_kind(code : kind_bits_t) return kind_t;
  function checksum(lanes : octet_vector) return std_ulogic_vector;
end package header_pkg;

package body header_pkg is
  function header_bits(tag_bits : natural) return positive is
  begin
    return 4 + 2 + 1 + 12 + tag_bits + 1;
  end function;

  function pack(h : header_t) return std_ulogic_vector is
    variable v : std_ulogic_vector(header_bits(h.tag'length) - 1 downto 0);
  begin
    v := (std_ulogic_vector(h.version), KIND_CODES(h.kind), h.urgent,
          std_ulogic_vector(h.length), h.tag, '0');
    v(0) := xor v(v'high downto 1);
    return v;
  end function;

  function decode_kind(code : kind_bits_t) return kind_t is
  begin
    for k in kind_t loop
      if KIND_CODES(k) = code then
        return k;
      end if;
    end loop;
    return data;
  end function;

  function unpack(v : std_ulogic_vector) return header_t is
    constant TAG_BITS : natural := v'length - header_bits(0);
    alias bits : std_ulogic_vector(v'length - 1 downto 0) is v;
    variable version : std_ulogic_vector(3 downto 0);
    variable code    : kind_bits_t;
    variable urgent  : std_ulogic;
    variable length  : std_ulogic_vector(11 downto 0);
    variable tag     : std_ulogic_vector(TAG_BITS - 1 downto 0);
    variable parity  : std_ulogic;
  begin
    (version, code, urgent, length, tag, parity) := bits;
    return (version => unsigned(version), kind => decode_kind(code), urgent => urgent,
            length => unsigned(length), tag => tag);
  end function;

  function to_lanes(v : std_ulogic_vector) return lane_vector is
    constant PADDED : std_ulogic_vector(8 * ((v'length + 7) / 8) - 1 downto 0) :=
      (1 to 8 * ((v'length + 7) / 8) - v'length => '0') & v;
    variable lanes : lane_vector(0 to PADDED'length / 8 - 1);
  begin
    for i in lanes'range loop
      lanes(i) := PADDED(8 * i + 7 downto 8 * i);
    end loop;
    return lanes;
  end function;

  function checksum(lanes : octet_vector) return std_ulogic_vector is
    variable sum : unsigned(8 downto 0) := (others => '0');
  begin
    for i in lanes'range loop
      sum := ('0' & sum(7 downto 0)) + unsigned('0' & lanes(i)) + sum(8 downto 8);
    end loop;
    return not std_ulogic_vector(sum(7 downto 0));
  end function;
end package body header_pkg;
