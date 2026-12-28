-- A port that a conversion stands between and its actual takes the index ranges
-- it leaves open from the conversion: in a formal part from the type mark or the
-- parameter of the function, in an actual part from the type mark or the result
-- of the function, which must give them. Those of a port of mode inout must be
-- the same both ways (LRM 5.3.2.2 e 3). A function of several parameters is no
-- conversion function but part of an expression (LRM 6.5.7.1).
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: mark: work.leaf(rtl)
-- CHECK-NEXT: port a : out bit_vector(3 downto 0)
-- CHECK-NEXT: port b : out bit_vector(1 to 4)
-- CHECK-NEXT: port c : out bit_vector(9 downto 6)
-- CHECK-NEXT: port d : in bit_vector(1 to 4)
-- CHECK-NEXT: port e : in ?
-- CHECK-NEXT: port f : inout bit_vector(1 to 4)
-- CHECK-NEXT: open_formal: work.one(rtl)
-- CHECK-NEXT: port a : out ?
-- CHECK-NEXT: open_actual: work.reads(rtl)
-- CHECK-NEXT: port d : in ?
-- CHECK-NEXT: port e : in ?
-- CHECK-NEXT: differ: work.both(rtl)
-- CHECK-NEXT: port f : inout ?
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0472]: port a of mode out takes the index ranges it leaves open from the conversion in the formal part, but bit_vector does not give them (LRM 5.3.2.2) (in instance :top:open_formal)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0472]: port d of mode in takes the index ranges it leaves open from the conversion in the actual part, but bit_vector does not give them (LRM 5.3.2.2) (in instance :top:open_actual)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0472]: the formal part gives inout port f the subtype bit_vector(1 to 4) and the actual part the subtype bit_vector(4 to 7), but their index ranges must be the same (LRM 5.3.2.2) (in instance :top:differ)
-- FILE: t.vhd
package p is
  type nibble is array (3 downto 0) of bit;
  type bits is array (natural range <>) of bit;
  subtype low is bit_vector(1 to 4);
  subtype high is bit_vector(4 to 7);
  function from_low (v : low) return bits;
  function from_bits (v : bit_vector(9 downto 6)) return nibble;
  function from_any (v : bit_vector) return nibble;
  function to_low (v : bits) return low;
  function two (v : bits; n : natural := 0) return bit_vector;
  function to_high (v : bits) return high;
end package;
package body p is
  function from_low (v : low) return bits is begin return bits(v); end function;
  function from_bits (v : bit_vector(9 downto 6)) return nibble is begin return nibble(v); end function;
  function from_any (v : bit_vector) return nibble is begin return nibble(v); end function;
  function two (v : bits; n : natural := 0) return bit_vector is begin return bit_vector(v); end function;
  function to_low (v : bits) return low is begin return bit_vector(v); end function;
  function to_high (v : bits) return high is begin return bit_vector(v); end function;
end package body;
entity leaf is
  port (
    a, b, c : out bit_vector;
    d, e : in bit_vector := "0";
    f : inout bit_vector);
end entity;
architecture rtl of leaf is begin end architecture;
entity reads is
  port (d, e : in bit_vector);
end entity;
architecture rtl of reads is begin end architecture;
entity one is
  port (a : out bit_vector);
end entity;
architecture rtl of one is begin end architecture;
entity both is
  port (f : inout bit_vector);
end entity;
architecture rtl of both is begin end architecture;
use work.p.all;
entity top is
end entity;
architecture rtl of top is
  signal n, m, o : nibble;
  signal s, t, u, w : bits(3 downto 0);
begin
  mark : entity work.leaf
    port map (nibble(a) => n, from_low(b) => s, from_bits(c) => m,
              d => to_low(t), e => open, from_low(f) => to_low(u));
  open_formal : entity work.one port map (from_any(a) => o);
  open_actual : entity work.reads port map (d => bit_vector(t), e => two(t));
  differ : entity work.both port map (from_low(f) => to_high(w));
end architecture;
