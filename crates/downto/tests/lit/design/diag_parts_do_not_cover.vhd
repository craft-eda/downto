-- A map whose parts do not cover a port exactly once connects nothing: the port
-- is unknown, for the error that elaboration reports (LRM 6.5.7.1). The other
-- ports keep their connections.
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unknown 0: the actual of port d of block b1: error, DT0472 at t.vhd:{{[0-9.]+}}: d(1) is not associated: each element of port d, which is associated individually, needs an actual (LRM 6.5.7.1) (in instance :top:b1)
-- CHECK-NEXT: unknown 1: the actual of port e of block b1: error, DT0472 at t.vhd:{{[0-9.]+}}: e(2) is associated more than once: each element of port e needs exactly one actual (LRM 6.5.7.1) (in instance :top:b1)
-- CHECK-NEXT: unknown 2: what instance i is bound to: error, DT0472 at t.vhd:{{[0-9.]+}}: d(1) is not associated: each element of port d, which is associated individually, needs an actual (LRM 6.5.7.1) (in instance :top:i)
-- CHECK: port 0 => unknown 0
-- CHECK-NEXT: port 1 => unknown 1
-- CHECK-NEXT: port 2(3) => b
-- CHECK-NEXT: port 2(2 downto 0) => v(2 downto 0)
-- CHECK-NEXT: instance i in block 0: unknown 2 at t.vhd:{{[0-9.]+}}
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0472]: d(1) is not associated: each element of port d, which is associated individually, needs an actual (LRM 6.5.7.1) (in instance :top:b1)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0472]: e(2) is associated more than once: each element of port e needs exactly one actual (LRM 6.5.7.1) (in instance :top:b1)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0472]: d(1) is not associated: each element of port d, which is associated individually, needs an actual (LRM 6.5.7.1) (in instance :top:i)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0472]: e(2) is associated more than once: each element of port e needs exactly one actual (LRM 6.5.7.1) (in instance :top:i)
-- FILE: t.vhd
entity leaf is
  port (d, e, g : in bit_vector(3 downto 0));
end entity;
architecture rtl of leaf is begin end architecture;
entity top is
end entity;
architecture rtl of top is
  signal a, b : bit;
  signal v : bit_vector(3 downto 0);
begin
  b1 : block
    port (d, e, g : in bit_vector(3 downto 0));
    port map (
      d(0) => a, d(3 downto 2) => "00",
      e(2 downto 0) => "000", e(3 downto 2) => "00",
      g(3) => b, g(2 downto 0) => v(2 downto 0));
  begin
  end block;
  i : entity work.leaf
    port map (
      d(0) => a, d(3 downto 2) => "00",
      e(2 downto 0) => "000", e(3 downto 2) => "00",
      g(3) => b, g(2 downto 0) => v(2 downto 0));
end architecture;
