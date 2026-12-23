-- The subtype indication of the actual of a generic type is checked by the
-- rules of every subtype indication (LRM 6.3, 6.5.7.2): an index
-- constraint on a subtype already constrained, on a scalar type or on an
-- element that is not an array, one with too many ranges and a range
-- constraint on an array type are each one DT0309, as in a signal
-- declaration, and the subtype the actual denotes is unknown in the
-- instance. Well-formed constraints, written as indexing or with `range`,
-- give the subtype of the port.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   signal s1 : sub
-- CHECK-NEXT:   signal s2 : integer
-- CHECK-NEXT:   signal s3 : arr(0 to 1)
-- CHECK-NEXT:   signal s4 : bit_vector(0 to 1)
-- CHECK-NEXT:   signal s5 : ok(0 to 1)(0 to 3)
-- CHECK-NEXT:   signal s6 : bit_vector(0 to 2)
-- CHECK-NEXT:   u1: work.leaf(a)
-- CHECK-NEXT:     generic t : ?
-- CHECK-NEXT:     port q : out ?
-- CHECK-NEXT:   u2: work.leaf(a)
-- CHECK-NEXT:     generic t : ?
-- CHECK-NEXT:     port q : out ?
-- CHECK-NEXT:   u3: work.leaf(a)
-- CHECK-NEXT:     generic t : ?
-- CHECK-NEXT:     port q : out ?
-- CHECK-NEXT:   u4: work.leaf(a)
-- CHECK-NEXT:     generic t : ?
-- CHECK-NEXT:     port q : out ?
-- CHECK-NEXT:   u5: work.leaf(a)
-- CHECK-NEXT:     generic t : ?
-- CHECK-NEXT:     port q : out ok(0 to 1)(0 to 3)
-- CHECK-NEXT:   u6: work.leaf(a)
-- CHECK-NEXT:     generic t : ?
-- CHECK-NEXT:     port q : out bit_vector(0 to 2)
-- CHECK-NEXT:   u7: work.leaf(a)
-- CHECK-NEXT:     generic t : ?
-- CHECK-NEXT:     port q : out ?
-- CHECK-NEXT:   u8: work.leaf(a)
-- CHECK-NEXT:     generic t : ?
-- CHECK-NEXT:     port q : out integer range 0 to 3
-- CHECK-NEXT: t.vhd:526..529: error[DT0309]: sub is already constrained and takes no index constraint
-- CHECK-NEXT: t.vhd:601..608: error[DT0309]: an index constraint needs an array type, and integer is an integer type
-- CHECK-NEXT: t.vhd:675..678: error[DT0309]: an index constraint needs an array type, and bit is an enumeration type
-- CHECK-NEXT: t.vhd:758..768: error[DT0309]: bit_vector has 1 dimension, but the index constraint has 2 ranges
-- CHECK-NEXT: t.vhd:1012..1022: error[DT0309]: a range constraint needs a scalar type, and bit_vector is an array type
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is
  generic (type t);
  port (q : out t);
end entity;
architecture a of leaf is
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
  subtype sub is bit_vector(0 to 1);
  type arr is array (natural range <>) of bit;
  type ok is array (natural range <>) of bit_vector;
  signal s1 : sub;
  signal s2 : integer;
  signal s3 : arr(0 to 1);
  signal s4 : bit_vector(0 to 1);
  signal s5 : ok(0 to 1)(0 to 3);
  signal s6 : bit_vector(0 to 2);
begin
  u1 : entity work.leaf generic map (t => sub(0 to 1)) port map (q => s1);
  u2 : entity work.leaf generic map (t => integer(3)) port map (q => s2);
  u3 : entity work.leaf generic map (t => arr(0 to 1)(0 to 1)) port map (q => s3);
  u4 : entity work.leaf generic map (t => bit_vector(0 to 1, 0 to 1)) port map (q => s4);
  u5 : entity work.leaf generic map (t => ok(0 to 1)(0 to 3)) port map (q => s5);
  u6 : entity work.leaf generic map (t => bit_vector(0 to 2)) port map (q => s6);
  u7 : entity work.leaf generic map (t => bit_vector range 0 to 1) port map (q => open);
  u8 : entity work.leaf generic map (t => integer range 0 to 3) port map (q => open);
end architecture;
