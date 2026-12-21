-- Two elements of an aggregate target that name the same record element
-- of one object, or one that names a part of what the other names,
-- identify that part twice (LRM 10.5.2.1, 10.6.2.1); names of different
-- elements, of different objects, or with indices that are not evaluated
-- here, do not (stmt_aggregate_target_element_paths.vhd). NVC 1.23.1
-- rejects r.a, r.q.c and sr.q.b named twice and accepts the other two;
-- GHDL 6.1.0 accepts all five, against the text.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:371..374: error[DT0321]: r is identified by more than one element of the aggregate target
-- CHECK-NEXT: t.vhd:392..403: error[DT0321]: r is identified by more than one element of the aggregate target
-- CHECK-NEXT: t.vhd:423..428: error[DT0321]: r is identified by more than one element of the aggregate target
-- CHECK-NEXT: t.vhd:451..454: error[DT0321]: r is identified by more than one element of the aggregate target
-- CHECK-NEXT: t.vhd:486..492: error[DT0321]: sr is identified by more than one element of the aggregate target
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
  end record;
  type pair is record
    x : bit_vector(0 to 1);
    y : bit_vector(0 to 1);
  end record;
  signal sr : rec;
begin
  process
    variable r : rec;
    variable p : pair;
  begin
    (r.a, r.a) := p;
    (r.a, r.a(0 to 1)) := p;
    (r.q.c, r.q.c) := r.a;
    (r.a(0), r.a) := r.a & r.a(0);
    (sr.q.b, sr.q.b) <= r.a;
    wait;
  end process;
end;
