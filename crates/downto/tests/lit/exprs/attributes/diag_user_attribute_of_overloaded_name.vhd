-- The prefix of an attribute name means what it means alone (LRM 8.6):
-- a name of two functions needs a signature. Both reference tools
-- reject it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: 135..136 x : std.standard.integer
-- CHECK-NEXT: 201..202 x : std.standard.bit
-- CHECK-NEXT: 275..276 2 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 304..313 f'latency : error
-- CHECK-NEXT: t.vhd:304..313: error[DT0330]: the prefix of attribute latency names 2 overloaded subprograms or enumeration literals; a signature must select one
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
end;
architecture a of e is
  attribute latency : natural;
  function f (x : integer) return integer is
  begin
    return x;
  end;
  function f (x : bit) return bit is
  begin
    return x;
  end;
  attribute latency of f [integer return integer] : function is 2;
  constant k : natural := f'latency;
begin
end;
