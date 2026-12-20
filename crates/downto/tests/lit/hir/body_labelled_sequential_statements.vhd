-- Labels of labelled sequential statements are declared first in the body; next and exit name them.
-- RUN: downto hir --bodies --unit work.e e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: body concurrent
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 0 signal s : (subtype bit)
-- CHECK-NEXT: 1 signal t : (subtype bit)
-- CHECK-NEXT: 2 signal v : (subtype bit_vector (index (downto 3 0)))
-- CHECK-NEXT: process
-- CHECK-NEXT: body concurrent
-- CHECK-NEXT: process
-- CHECK-NEXT: body process
-- CHECK-NEXT: 0 label outer loop
-- CHECK-NEXT: 1 label inner loop
-- CHECK-NEXT: 2 label chk if
-- CHECK-NEXT: 3 label w wait
-- CHECK-NEXT: 4 variable x : (subtype integer)
-- CHECK-NEXT: outer: for parameter i in (to 0 3) loop
-- CHECK-NEXT: inner: while true loop
-- CHECK-NEXT: next outer when (= i 1)
-- CHECK-NEXT: exit inner
-- CHECK-NEXT: chk: if
-- CHECK-NEXT: when (= x 0)
-- CHECK-NEXT: null
-- CHECK-NEXT: w: wait
-- CHECK-NOT: {{[a-z]}}
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  signal s, t : bit;
  signal v : bit_vector(3 downto 0);
begin
  process
    variable x : integer;
  begin
    outer : for i in 0 to 3 loop
      inner : while true loop
        next outer when i = 1;
        exit inner;
      end loop inner;
    end loop outer;
    chk : if x = 0 then
      null;
    end if chk;
    w : wait;
  end process;
end architecture;
