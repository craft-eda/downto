-- A local port may be the actual of a formal of the same name in the modes
-- of LRM 6.5.6.3 a to e: any but linkage for a formal of mode in, out,
-- inout or buffer for a formal of mode out, inout or buffer, and any for a
-- formal of mode linkage (LRM 7.3.3).
-- RUN: downto elab --top work.top t.vhd | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   signal s : bit_vector(0 to 13)
-- CHECK-NEXT:   u0: work.leaf(a) [component leaf]
-- CHECK-NEXT:     port i1 : in bit
-- CHECK-NEXT:     port i2 : in bit
-- CHECK-NEXT:     port i3 : in bit
-- CHECK-NEXT:     port i4 : in bit
-- CHECK-NEXT:     port o1 : out bit
-- CHECK-NEXT:     port o2 : out bit
-- CHECK-NEXT:     port o3 : out bit
-- CHECK-NEXT:     port x1 : inout bit
-- CHECK-NEXT:     port x2 : inout bit
-- CHECK-NEXT:     port x3 : inout bit
-- CHECK-NEXT:     port b1 : buffer bit
-- CHECK-NEXT:     port b2 : buffer bit
-- CHECK-NEXT:     port b3 : buffer bit
-- CHECK-NEXT:     port l1 : linkage bit
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is
  port (i1, i2, i3, i4 : in bit; o1, o2, o3 : out bit; x1, x2, x3 : inout bit;
        b1, b2, b3 : buffer bit; l1 : linkage bit);
end entity;
architecture a of leaf is
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
  component leaf is
    port (i1 : in bit; i2 : out bit; i3 : inout bit; i4 : buffer bit;
          o1 : out bit; o2 : inout bit; o3 : buffer bit;
          x1 : out bit; x2 : inout bit; x3 : buffer bit;
          b1 : out bit; b2 : inout bit; b3 : buffer bit; l1 : in bit);
  end component;
  signal s : bit_vector(0 to 13);
begin
  u0 : leaf port map (s(0), s(1), s(2), s(3), s(4), s(5), s(6), s(7), s(8), s(9),
                      s(10), s(11), s(12), s(13));
end architecture;
