-- In the port map of an unknown entity, a function that is applied in a
-- formal part is a conversion of the formal and is resolved, also where
-- its result is indexed, which no formal part allows (LRM 6.5.7.1); the
-- formal, as q, is not known.
-- RUN: not downto bind t.vhd 2>&1 | FileCheck %s
-- CHECK:   299..300 f -> work.top(a).f@function
-- CHECK-NEXT:   301..302 q -> unresolved
-- CHECK:   313..314 f -> work.top(a).f@function
-- CHECK-NEXT:   315..316 q -> unresolved
-- CHECK:   324..325 q -> unresolved
-- CHECK-NEXT:   329..330 f -> work.top(a).f@function
-- CHECK-NEXT:   331..332 s -> work.top(a).s@signal
-- CHECK: t.vhd:285..288: error[DT0202]: no design unit vendor.sub
-- CHECK-NOT: error
-- FILE: t.vhd
library vendor;
entity top is end entity;
architecture a of top is
  type pair is array (1 to 2) of bit_vector(1 to 2);
  function f(x : bit_vector) return bit_vector is
  begin
    return x;
  end function;
  signal s : bit_vector(1 to 2);
  signal b : bit;
begin
  u : entity vendor.sub port map (f(q)(1) => b, f(q) => s, q(1)(f(s)'low) => b);
end architecture;
