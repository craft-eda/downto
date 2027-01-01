-- An instance or block with an association that the design does not know is refused,
-- such as one with an external name of an alias in an actual or with an expression
-- in the port map of a binding indication (WS-11, WS-12, LRM 7.3.2.1, 8.7).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 1: work.top(rtl)
-- CHECK: block 1: refused (unknown) at t.vhd:{{[0-9.]+}}: the design does not know the actual of port p of block b0
-- CHECK-NEXT: instance 0: refused (unknown) at t.vhd:{{[0-9.]+}}: the design does not know the actual of port i of instance u0
-- CHECK-NEXT: instance 1: refused (unknown) at t.vhd:{{[0-9.]+}}: the design does not know the actual of port i of instance u1
-- CHECK: t.vhd:{{[0-9.]+}}: warning[DT0700]: instance u0 is refused: the design does not know the actual of port i of instance u0 (in work.top(rtl))
-- CHECK: t.vhd:{{[0-9.]+}}: warning[DT0700]: instance u1 is refused: the design does not know the actual of port i of instance u1 (in work.top(rtl))
-- CHECK: t.vhd:{{[0-9.]+}}: warning[DT0700]: block b0 is refused: the design does not know the actual of port p of block b0 (in work.top(rtl))
-- FILE: t.vhd
entity leaf is
  port (i : in bit; o : out bit);
end entity;
architecture rtl of leaf is
  alias ai is i;
  alias ao is o;
begin
  o <= not i;
end architecture;
entity top is
  port (a : in bit; q : out bit_vector(0 to 2));
end entity;
architecture rtl of top is
  component cell is
    port (x : in bit; y : out bit);
  end component;
  for u0 : cell use entity work.leaf port map (i => x and '1', o => y);
begin
  u0 : cell port map (x => a, y => q(0));
  -- An external name of an alias as the actual.
  u1 : entity work.leaf port map (i => << signal u0.ai : bit >>, o => q(1));
  b0 : block
    port (p : in bit);
    port map (p => << signal u0.ao : bit >>);
  begin
    q(2) <= p;
  end block;
end architecture;
