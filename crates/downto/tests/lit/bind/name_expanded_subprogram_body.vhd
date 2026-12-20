-- Inside a subprogram body the subprogram name denotes an enclosing
-- construct, so fn.v is an expanded name of the local variable (LRM 8.3).
-- Outside, fn is a function call and fn.f selects an element of its record
-- result, which waits for the result type.
-- RUN: downto bind --unit work.e e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 42..43 e -> work.e@entity
-- CHECK-NEXT: 76..79 bit -> std.standard.bit@type
-- CHECK-NEXT: 116..119 rec -> work.e(a).rec@type
-- CHECK-NEXT: 140..143 rec -> work.e(a).rec@type
-- CHECK-NEXT: 157..158 v -> work.e(a).fn.v@variable
-- CHECK-NEXT: 159..160 f -> deferred(field)
-- CHECK-NEXT: 164..166 fn -> work.e(a).fn@function
-- CHECK-NEXT: 167..168 v -> work.e(a).fn.v@variable
-- CHECK-NEXT: 169..170 f -> deferred(field)
-- CHECK-NEXT: 183..184 v -> work.e(a).fn.v@variable
-- CHECK-NEXT: 215..218 bit -> std.standard.bit@type
-- CHECK-NEXT: 228..229 s -> work.e(a).s@signal
-- CHECK-NEXT: 233..235 fn -> work.e(a).fn@function
-- CHECK-NEXT: 236..237 f -> deferred(field)
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  type rec is record
    f : bit;
  end record;
  function fn return rec is
    variable v : rec;
  begin
    v.f := fn.v.f;
    return v;
  end function;
  signal s : bit;
begin
  s <= fn.f;
end architecture;
