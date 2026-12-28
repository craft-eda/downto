-- A port that a conversion stands between and its actual takes the index ranges
-- it leaves open from the conversion: in a formal part from the type mark or the
-- parameter of the function, in an actual part from the type mark or the result
-- of the function (LRM 5.3.2.2 e 3). Where neither gives them they are unknown,
-- and those of a port of mode inout must be the same both ways.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: mark: work.leaf(rtl)
-- CHECK-NEXT: port a : out bit_vector(3 downto 0)
-- CHECK-NEXT: port b : out bit_vector(1 to 4)
-- CHECK-NEXT: port c : out bit_vector(9 downto 6)
-- CHECK-NEXT: port d : in bit_vector(1 to 4)
-- CHECK-NEXT: port e : in ?
-- CHECK-NEXT: port f : inout bit_vector(1 to 4)
-- CHECK-NEXT: unknown: work.one(rtl)
-- CHECK-NEXT: port a : out ?
-- CHECK-NEXT: differ: work.both(rtl)
-- CHECK-NEXT: port f : inout ?
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0472]: the formal part gives inout port f the subtype bit_vector(1 to 4) and the actual part the subtype bit_vector(4 to 7), but their index ranges must be the same (LRM 5.3.2.2) (in instance :top:differ)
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
  function to_high (v : bits) return high;
end package;
package body p is
  function from_low (v : low) return bits is begin return bits(v); end function;
  function from_bits (v : bit_vector(9 downto 6)) return nibble is begin return nibble(v); end function;
  function from_any (v : bit_vector) return nibble is begin return nibble(v); end function;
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
              d => to_low(t), e => bit_vector(t), from_low(f) => to_low(u));
  unknown : entity work.one port map (from_any(a) => o);
  differ : entity work.both port map (from_low(f) => to_high(w));
end architecture;
