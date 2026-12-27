-- A signature selects one of several overloaded subprograms, and a name without
-- one stands for all of its class; a body is no named entity of its own (DS-5,
-- LRM 7.2).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: attribute work.top(rtl).n of work.top(rtl).f[std.standard.bit return std.standard.bit] : type 0 = 1 at
-- CHECK-NEXT: attribute work.top(rtl).m of work.top(rtl).f[std.standard.bit return std.standard.bit] : type 0 = 2 at
-- CHECK-NEXT: attribute work.top(rtl).m of work.top(rtl).f[std.standard.integer return std.standard.bit] : type 0 = 2 at
-- CHECK-NEXT: attribute work.top(rtl).n of work.top(rtl).f[std.standard.bit] : type 0 = 3 at
-- CHECK-NOT: attribute work
-- FILE: t.vhd
entity top is
end entity;
architecture rtl of top is
  attribute n : integer;
  attribute m : integer;
  function f (a : bit) return bit;
  function f (a : integer) return bit is
  begin
    return '1';
  end function;
  function f (a : bit) return bit is
  begin
    return a;
  end function;
  procedure f (a : bit) is
  begin
  end procedure;
  attribute n of f [bit return bit] : function is 1;
  attribute m of f : function is 2;
  attribute n of f : procedure is 3;
begin
end architecture;
