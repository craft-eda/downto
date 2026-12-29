-- A formal part names its formal by selection, so a formal hides a label,
-- package or package instance of its name that is directly visible there (LRM
-- 12.3). The name of a conversion function that a package gives is one of the
-- package, also where no formal has that name (6.5.7.1).
-- RUN: downto bind --unit work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: {{[0-9.]+}} k -> work.k@package
-- CHECK: {{[0-9.]+}} q -> work.q@package-instance
-- CHECK: {{[0-9.]+}} k -> work.k@package
-- CHECK: {{[0-9.]+}} p -> formal work.leaf.p@port
-- CHECK: {{[0-9.]+}} p -> formal work.leaf.p@port
-- CHECK: {{[0-9.]+}} p -> formal work.leaf.p@port
-- CHECK: {{[0-9.]+}} k -> formal work.leaf.k@port
-- CHECK: {{[0-9.]+}} k -> formal work.leaf.k@port
-- CHECK: {{[0-9.]+}} k -> formal work.leaf.k@port
-- CHECK: {{[0-9.]+}} q -> formal work.leaf.q@port
-- CHECK: {{[0-9.]+}} q -> formal work.leaf.q@port
-- CHECK: {{[0-9.]+}} q -> formal work.leaf.q@port
-- CHECK: {{[0-9.]+}} g -> formal work.leaf.g@port
-- CHECK: {{[0-9.]+}} g -> formal work.leaf.g@port
-- CHECK: {{[0-9.]+}} g -> formal work.leaf.g@port
-- CHECK: {{[0-9.]+}} k -> work.k@package
-- CHECK-NEXT: {{[0-9.]+}} inv -> work.k.inv@function
-- CHECK-NEXT: {{[0-9.]+}} o -> formal work.leaf.o@port
-- CHECK: {{[0-9.]+}} q -> work.q@package-instance
-- CHECK-NEXT: {{[0-9.]+}} inv -> work.q.inv@function
-- CHECK-NEXT: {{[0-9.]+}} r -> formal work.leaf.r@port
-- CHECK: {{[0-9.]+}} inv -> work.k.inv@function
-- CHECK-NEXT: {{[0-9.]+}} s -> formal work.leaf.s@port
-- CHECK: {{[0-9.]+}} p -> formal
-- CHECK: {{[0-9.]+}} p -> formal
-- CHECK: {{[0-9.]+}} p -> formal
-- CHECK: {{[0-9.]+}} k -> formal
-- CHECK: {{[0-9.]+}} k -> formal
-- CHECK: {{[0-9.]+}} k -> formal
-- CHECK: {{[0-9.]+}} q -> formal
-- CHECK: {{[0-9.]+}} q -> formal
-- CHECK: {{[0-9.]+}} q -> formal
-- CHECK: {{[0-9.]+}} g -> formal
-- CHECK: {{[0-9.]+}} g -> formal
-- CHECK: {{[0-9.]+}} g -> formal
-- CHECK-NOT: error
-- FILE: t.vhd
package gp is
  generic (w : integer);
  function inv (b : bit) return bit;
end package;
package body gp is
  function inv (b : bit) return bit is begin return not b; end function;
end package body;
package k is
  type rec is record c : bit; v : bit_vector(1 downto 0); end record;
  function inv (b : bit) return bit;
end package;
package body k is
  function inv (b : bit) return bit is begin return not b; end function;
end package body;
package q is new work.gp generic map (w => 1);
use work.k.all;
entity leaf is
  port (p : in rec; k : in rec; q : in rec; g : in rec; o, r, s : out bit);
end entity;
architecture rtl of leaf is begin end architecture;
use work.k.all;
entity top is
  generic (package g is new work.gp generic map (<>));
end entity;
architecture rtl of top is
  use work.q;
  use work.k;
  signal a, b, c, x, y, z : bit;
  procedure pr (signal p, k, q, g : in rec) is begin end procedure;
begin
  p : block begin
    u : entity work.leaf port map (
      p.v(1) => a, p.v(0) => b, p.c => c,
      k.v(1) => a, k.v(0) => b, k.c => c,
      q.v(1) => a, q.v(0) => b, q.c => c,
      g.v(1) => a, g.v(0) => b, g.c => c,
      work.k.inv(o) => x, work.q.inv(r) => y, inv(s) => z);
    pr (p.v(1) => a, p.v(0) => b, p.c => c,
        k.v(1) => a, k.v(0) => b, k.c => c,
        q.v(1) => a, q.v(0) => b, q.c => c,
        g.v(1) => a, g.v(0) => b, g.c => c);
  end block;
end architecture;
