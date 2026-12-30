-- A call that names its parameter converts a signal or a port in a port map as one by
-- position does, in every mode and on both sides, in instances and blocks. A call of
-- an expression has an anonymous signal in either form (WS-11, LRM 6.5.7.1).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 1: work.top(rtl)
-- CHECK: block 1 b0 in 0: block at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port p : in type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port r : out type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port 0 => subprogram 0(s) : type 0
-- CHECK-NEXT: subprogram 0(port 1) => q(8)
-- CHECK-NEXT: instance u0 in block 0: unit 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port 0 => subprogram 0(s) : type 0
-- CHECK-NEXT: subprogram 0(port 1) => subprogram 0(u) : type 0
-- CHECK-NEXT: subprogram 0(port 2) => q(0)
-- CHECK-NEXT: subprogram 0(port 3) => q(1)
-- CHECK-NEXT: instance u1 in block 0: unit 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port 0 => subprogram 0(s) : type 0
-- CHECK-NEXT: subprogram 0(port 1) => subprogram 0(v) : type 0
-- CHECK-NEXT: subprogram 0(port 2) => q(2)
-- CHECK-NEXT: subprogram 0(port 3) => q(3)
-- CHECK-NOT: anonymous
-- CHECK: signal <u2.i> in block 0 for instance 2 connection 0 at t.vhd:{{[0-9.]+}}: anonymous
-- CHECK-NEXT: assign <u2.i> : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (not (s and t))
-- CHECK-NEXT: signal <u3.i> in block 0 for instance 3 connection 0 at t.vhd:{{[0-9.]+}}: anonymous
-- CHECK-NEXT: assign <u3.i> : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (not s)
-- CHECK-NEXT: sources of q: item 0, block 1 connection 1, instance 0 connection 2
-- CHECK-NEXT: sources of u: instance 0 connection 1; unresolved
-- CHECK-NEXT: sources of v: instance 1 connection 1; unresolved
-- CHECK-NEXT: sources of r: item 1; unresolved
-- FILE: t.vhd
entity leaf is
  port (i : in bit; io : inout bit; o : out bit; b : buffer bit);
end entity;
architecture rtl of leaf is
begin
  o <= i;
  b <= not i;
  io <= i;
end architecture;
entity top is
  port (s, t : in bit; q : out bit_vector(0 to 9));
end entity;
architecture rtl of top is
  function f(x : bit) return bit is
  begin
    return not x;
  end function;
  signal u, v : bit;
begin
  u0 : entity work.leaf
    port map (i => f(s), f(io) => f(u), f(o) => q(0), f(b) => q(1));
  u1 : entity work.leaf
    port map (i => f(x => s), f(x => io) => f(x => v), f(x => o) => q(2), f(x => b) => q(3));
  u2 : entity work.leaf
    port map (i => f(x => s and t), io => open, o => q(4), b => q(5));
  u3 : entity work.leaf
    port map (i => inertial f(x => s), io => open, o => q(6), b => q(7));
  b0 : block
    port (p : in bit; r : out bit);
    port map (p => f(x => s), f(x => r) => q(8));
  begin
    r <= p;
  end block;
  q(9) <= u xor v;
end architecture;
