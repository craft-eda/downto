-- A generate parameter is a constant of the discrete range's type.
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: type work.e(a).state : enumeration (a, b, c)
-- CHECK-NEXT: implicit "=" [work.e(a).state, work.e(a).state return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.e(a).state, work.e(a).state return std.standard.boolean]
-- CHECK-NEXT: implicit "<" [work.e(a).state, work.e(a).state return std.standard.boolean]
-- CHECK-NEXT: implicit "<=" [work.e(a).state, work.e(a).state return std.standard.boolean]
-- CHECK-NEXT: implicit ">" [work.e(a).state, work.e(a).state return std.standard.boolean]
-- CHECK-NEXT: implicit ">=" [work.e(a).state, work.e(a).state return std.standard.boolean]
-- CHECK-NEXT: implicit minimum [work.e(a).state, work.e(a).state return work.e(a).state]
-- CHECK-NEXT: implicit maximum [work.e(a).state, work.e(a).state return work.e(a).state]
-- CHECK-NEXT: implicit to_string [work.e(a).state return std.standard.string]
-- CHECK-NEXT: literal work.e(a).a : work.e(a).state
-- CHECK-NEXT: literal work.e(a).b : work.e(a).state
-- CHECK-NEXT: literal work.e(a).c : work.e(a).state
-- CHECK-NEXT: generate-parameter work.e(a).g.s : work.e(a).state
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is end;
architecture a of e is
  type state is (a, b, c);
begin
  g : for s in state generate
  end generate;
end;
