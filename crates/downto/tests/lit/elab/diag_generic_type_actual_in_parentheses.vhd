-- A type mark in parentheses is no subtype indication, so it is no actual of
-- a generic type (LRM 6.3, 6.5.7.2): it is reported at the actual, and the
-- instance is elaborated with what the generic type denotes left open.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT:   signal w : bit
-- CHECK-NEXT:   u: work.leaf(a)
-- CHECK-NEXT:     generic t : ?
-- CHECK-NEXT:     port z : in ?
-- CHECK-NEXT: t.vhd:232..237: error[DT0350]: the actual of a generic type must be a subtype indication, and this expression is none (LRM 6.5.7.2)
-- CHECK-NOT: error[
-- FILE: t.vhd
entity leaf is
  generic (type t);
  port (z : in t);
end entity;
architecture a of leaf is
begin
end architecture;
entity top is
end entity;
architecture a of top is
  signal w : bit;
begin
  u : entity work.leaf generic map (t => (bit)) port map (z => w);
end architecture;
