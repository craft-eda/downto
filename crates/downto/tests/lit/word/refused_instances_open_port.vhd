-- The anonymous signal of an expression takes the index range of an unconstrained port
-- from its value, which nothing gives before the design runs. The instance is refused
-- for the subtype (WS-11, WS-12, LRM 6.5.6.3).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 1: work.top(rtl)
-- CHECK: port 0 => type 2'((s & t)) : type 2
-- CHECK-NOT: anonymous
-- CHECK: instance 0: refused (unknown) at t.vhd:{{[0-9.]+}}: the subtype of the anonymous signal that has the value of the actual is not known (LRM 6.5.6.3)
-- CHECK: t.vhd:{{[0-9.]+}}: warning[DT0700]: instance u0 is refused: the subtype of the anonymous signal that has the value of the actual is not known (LRM 6.5.6.3) (in work.top(rtl))
-- FILE: t.vhd
entity leaf is
  port (i : in bit_vector; o : out bit);
end entity;
architecture rtl of leaf is
begin
  o <= i(i'left);
end architecture;
entity top is
  port (s, t : in bit; q : out bit);
end entity;
architecture rtl of top is
begin
  u0 : entity work.leaf port map (i => bit_vector'(s & t), o => q);
end architecture;
