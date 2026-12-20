library ieee;
use ieee.numeric_bit_unsigned.all;

package dma_pkg is
  constant ADDR_BITS : positive := 8;
  constant LEN_BITS  : positive := 4;
  constant DESC_BITS : positive := 3 * ADDR_BITS + LEN_BITS + 1;

  subtype addr_t is bit_vector(ADDR_BITS - 1 downto 0);
  subtype len_t is bit_vector(LEN_BITS - 1 downto 0);
  subtype desc_word_t is bit_vector(DESC_BITS - 1 downto 0);

  -- Rows are memory words, columns are bit positions.
  type bit_matrix is array (natural range <>, natural range <>) of bit;

  type descriptor is record
    src  : addr_t;
    dst  : addr_t;
    nxt  : addr_t;
    len  : len_t;
    last : bit;
  end record;

  constant NULL_DESC : descriptor := (src | dst | nxt => (others => '0'), len => (others => '0'), last => '1');

  function pack(d : descriptor) return desc_word_t;
  function unpack(w : desc_word_t) return descriptor;
  function get_row(m : bit_matrix; r : natural) return bit_vector;
  procedure set_row(variable m : inout bit_matrix; r : natural; v : bit_vector);
  function bits_for(count : positive) return natural;
end package dma_pkg;

package body dma_pkg is
  function pack(d : descriptor) return desc_word_t is
  begin
    return d.src & d.dst & d.nxt & d.len & d.last;
  end function;

  function unpack(w : desc_word_t) return descriptor is
    alias v : bit_vector(DESC_BITS - 1 downto 0) is w;
    variable d : descriptor;
  begin
    d.src  := v(DESC_BITS - 1 downto DESC_BITS - ADDR_BITS);
    d.dst  := v(DESC_BITS - ADDR_BITS - 1 downto DESC_BITS - 2 * ADDR_BITS);
    d.nxt  := v(LEN_BITS + ADDR_BITS downto LEN_BITS + 1);
    d.len  := v(LEN_BITS downto 1);
    d.last := v(0);
    return d;
  end function;

  function get_row(m : bit_matrix; r : natural) return bit_vector is
    variable result : bit_vector(m'length(2) - 1 downto 0);
    variable k      : natural := 0;
  begin
    for c in m'reverse_range(2) loop
      result(k) := m(r, c);
      k := k + 1;
    end loop;
    return result;
  end function;

  procedure set_row(variable m : inout bit_matrix; r : natural; v : bit_vector) is
    alias vv : bit_vector(v'length - 1 downto 0) is v;
    variable k : natural := 0;
  begin
    for c in m'reverse_range(2) loop
      m(r, c) := vv(k);
      k := k + 1;
    end loop;
  end procedure;

  function bits_for(count : positive) return natural is
    variable n : natural := 0;
  begin
    while 2 ** n < count loop
      n := n + 1;
    end loop;
    return n;
  end function;
end package body dma_pkg;
