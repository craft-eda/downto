-- Elements of an aggregate target that name different record elements of
-- one object, the same element of different objects, or elements by
-- indices this stage does not evaluate, identify no part twice (LRM
-- 10.5.2.1, 10.6.2.1). NVC 1.23.1 and GHDL 6.1.0 accept it.
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NOT: error
-- FILE: t.vhd
entity e is end;
architecture a of e is
  type inner is record
    b : bit;
    c : bit;
  end record;
  type rec is record
    a : bit_vector(0 to 1);
    q : inner;
    d : bit;
  end record;
  type pair is record
    x : bit_vector(0 to 1);
    y : bit_vector(0 to 1);
  end record;
  signal sr : rec;
begin
  process
    variable r, t : rec;
    variable p : pair;
  begin
    (r.a, t.a) := p;
    (r.q.b, r.q.c) := r.a;
    (r.d, r.q.b) := r.a;
    (r.a(0), r.a(1)) := r.a;
    (sr.q.b, sr.q.c) <= r.a;
    wait;
  end process;
end;
