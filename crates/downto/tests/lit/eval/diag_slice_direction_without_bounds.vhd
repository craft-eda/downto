-- The direction of a slice is that of the index range of its prefix (LRM
-- 8.5), an error of analysis also where the bounds are not known: a range
-- shows its own direction, and a declaration that of an object, through
-- subtypes, aliases and other slices. The direction of the index range of a
-- parameter or port whose declaration leaves it open is not known.
-- RUN: not downto eval t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT:   subtype work.e(a).word : deferred (generic)
-- CHECK-NEXT:   subtype work.e(a).same : deferred (generic)
-- CHECK-NEXT:   type work.e(a).up : deferred (generic)
-- CHECK-NEXT: t.vhd:511..519: error[DT0406]: this slice is ascending, but the index range of its prefix is descending (LRM 8.5)
-- CHECK-NEXT: t.vhd:531..537: error[DT0406]: this slice is ascending, but the index range of its prefix is descending (LRM 8.5)
-- CHECK-NEXT: t.vhd:549..555: error[DT0406]: this slice is ascending, but the index range of its prefix is descending (LRM 8.5)
-- CHECK-NEXT: t.vhd:589..597: error[DT0406]: this slice is ascending, but the index range of its prefix is descending (LRM 8.5)
-- CHECK-NEXT: t.vhd:609..617: error[DT0406]: this slice is ascending, but the index range of its prefix is descending (LRM 8.5)
-- CHECK-NEXT: t.vhd:629..641: error[DT0406]: this slice is descending, but the index range of its prefix is ascending (LRM 8.5)
-- CHECK-NEXT: t.vhd:733..741: error[DT0406]: this slice is ascending, but the index range of its prefix is descending (LRM 8.5)
-- CHECK-NEXT: t.vhd:755..763: error[DT0406]: this slice is ascending, but the index range of its prefix is descending (LRM 8.5)
-- CHECK-NEXT: t.vhd:794..809: error[DT0406]: this slice is ascending, but the index range of its prefix is descending (LRM 8.5)
-- CHECK-NEXT: t.vhd:821..828: error[DT0406]: this slice is ascending, but the index range of its prefix is descending (LRM 8.5)
-- CHECK-NEXT: t.vhd:835..847: error[DT0406]: this slice is descending, but the index range of its prefix is ascending (LRM 8.5)
-- CHECK-NEXT: t.vhd:1041..1049: error[DT0406]: this slice is ascending, but the index range of its prefix is descending (LRM 8.5)
-- CHECK-NEXT: t.vhd:1079..1087: error[DT0406]: this slice is ascending, but the index range of its prefix is descending (LRM 8.5)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
  generic (n : natural := 4);
  port (idx : in natural; u : in bit_vector; o : out bit_vector(3 downto 0));
end entity;
architecture a of e is
  subtype word is bit_vector(n - 1 downto 0);
  subtype same is word;
  type up is array (0 to n) of bit;
  type rec is record
    f : bit_vector(3 downto 0);
  end record;
  signal b : bit_vector(7 downto 0);
  signal g : same;
  signal t : up;
  signal r : rec;
  alias c : bit_vector(1 to n) is g;
  alias w is g;
begin
  o <= b(idx downto 1);
  o <= b(idx to 3);
  o <= b(n to 7);
  o <= g(0 to 3);
  o <= g(3 downto 0);
  o <= g(idx to n);
  o <= w(0 to idx);
  o <= c(idx downto 1);
  o <= c(1 to idx);
  o <= u(0 to idx);
  o <= u(idx downto 0);
  o <= g(n - 2 downto 0)(1 to idx);
  o <= r.f(idx to 3);
  o <= b(g'range);
  o <= b(g'reverse_range);
  o <= b(t'range);
  t(idx downto 0) <= t(0 to idx);
  process
    procedure p(x : in bit_vector; y : in word) is
      variable v : bit_vector(x'range);
    begin
      v := x(0 to idx);
      v := v(idx downto 0);
      v := y(0 to idx);
      return;
      v := y(idx to 0);
    end procedure;
  begin
    p(b, g);
    wait;
  end process;
end architecture;
