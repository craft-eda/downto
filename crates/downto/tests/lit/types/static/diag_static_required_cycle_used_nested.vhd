-- A type on a cycle through an incomplete type (LRM 5.4.2) that
-- in an architecture is used in a process and in a function inside it.
-- The cycle is reported once (DT0306); what is defined through it is of
-- unknown class and reports nothing more (LRM 9.4).
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(rtl) architecture t.vhd
-- CHECK-NEXT:   type work.e(rtl).a : incomplete
-- CHECK-NEXT:   type work.e(rtl).lb : array (0 to 1 : std.standard.integer) of work.e(rtl).a
-- CHECK-NEXT:     implicit "=" [work.e(rtl).lb, work.e(rtl).lb return std.standard.boolean]
-- CHECK-NEXT:     implicit "/=" [work.e(rtl).lb, work.e(rtl).lb return std.standard.boolean]
-- CHECK-NEXT:     implicit "&" [work.e(rtl).lb, work.e(rtl).lb return work.e(rtl).lb]
-- CHECK-NEXT:     implicit "&" [work.e(rtl).lb, work.e(rtl).a return work.e(rtl).lb]
-- CHECK-NEXT:     implicit "&" [work.e(rtl).a, work.e(rtl).lb return work.e(rtl).lb]
-- CHECK-NEXT:     implicit "&" [work.e(rtl).a, work.e(rtl).a return work.e(rtl).lb]
-- CHECK-NEXT:   type work.e(rtl).a : array (0 to 1 : std.standard.integer) of work.e(rtl).lb
-- CHECK-NEXT:     implicit "=" [work.e(rtl).a, work.e(rtl).a return std.standard.boolean]
-- CHECK-NEXT:     implicit "/=" [work.e(rtl).a, work.e(rtl).a return std.standard.boolean]
-- CHECK-NEXT:     implicit "&" [work.e(rtl).a, work.e(rtl).a return work.e(rtl).a]
-- CHECK-NEXT:     implicit "&" [work.e(rtl).a, work.e(rtl).lb return work.e(rtl).a]
-- CHECK-NEXT:     implicit "&" [work.e(rtl).lb, work.e(rtl).a return work.e(rtl).a]
-- CHECK-NEXT:     implicit "&" [work.e(rtl).lb, work.e(rtl).lb return work.e(rtl).a]
-- CHECK-NEXT:   subtype work.e(rtl).process#1.s4 : work.e(rtl).lb
-- CHECK-NEXT:   type work.e(rtl).process#1.r4 : integer range 0 to s4'length
-- CHECK-NEXT:     implicit "=" [work.e(rtl).process#1.r4, work.e(rtl).process#1.r4 return std.standard.boolean]
-- CHECK-NEXT:     implicit "/=" [work.e(rtl).process#1.r4, work.e(rtl).process#1.r4 return std.standard.boolean]
-- CHECK-NEXT:     implicit "<" [work.e(rtl).process#1.r4, work.e(rtl).process#1.r4 return std.standard.boolean]
-- CHECK-NEXT:     implicit "<=" [work.e(rtl).process#1.r4, work.e(rtl).process#1.r4 return std.standard.boolean]
-- CHECK-NEXT:     implicit ">" [work.e(rtl).process#1.r4, work.e(rtl).process#1.r4 return std.standard.boolean]
-- CHECK-NEXT:     implicit ">=" [work.e(rtl).process#1.r4, work.e(rtl).process#1.r4 return std.standard.boolean]
-- CHECK-NEXT:     implicit minimum [work.e(rtl).process#1.r4, work.e(rtl).process#1.r4 return work.e(rtl).process#1.r4]
-- CHECK-NEXT:     implicit maximum [work.e(rtl).process#1.r4, work.e(rtl).process#1.r4 return work.e(rtl).process#1.r4]
-- CHECK-NEXT:     implicit to_string [work.e(rtl).process#1.r4 return std.standard.string]
-- CHECK-NEXT:     implicit "+" [work.e(rtl).process#1.r4, work.e(rtl).process#1.r4 return work.e(rtl).process#1.r4]
-- CHECK-NEXT:     implicit "-" [work.e(rtl).process#1.r4, work.e(rtl).process#1.r4 return work.e(rtl).process#1.r4]
-- CHECK-NEXT:     implicit "+" [work.e(rtl).process#1.r4 return work.e(rtl).process#1.r4]
-- CHECK-NEXT:     implicit "-" [work.e(rtl).process#1.r4 return work.e(rtl).process#1.r4]
-- CHECK-NEXT:     implicit "abs" [work.e(rtl).process#1.r4 return work.e(rtl).process#1.r4]
-- CHECK-NEXT:     implicit "*" [work.e(rtl).process#1.r4, work.e(rtl).process#1.r4 return work.e(rtl).process#1.r4]
-- CHECK-NEXT:     implicit "/" [work.e(rtl).process#1.r4, work.e(rtl).process#1.r4 return work.e(rtl).process#1.r4]
-- CHECK-NEXT:     implicit "mod" [work.e(rtl).process#1.r4, work.e(rtl).process#1.r4 return work.e(rtl).process#1.r4]
-- CHECK-NEXT:     implicit "rem" [work.e(rtl).process#1.r4, work.e(rtl).process#1.r4 return work.e(rtl).process#1.r4]
-- CHECK-NEXT:     implicit "**" [work.e(rtl).process#1.r4, std.standard.integer return work.e(rtl).process#1.r4]
-- CHECK-NEXT:   function work.e(rtl).process#1.f : [return std.standard.integer]
-- CHECK-NEXT:   subtype work.e(rtl).process#1.f.s5 : work.e(rtl).lb
-- CHECK-NEXT:   type work.e(rtl).process#1.f.r5 : integer range 0 to s5'length
-- CHECK-NEXT:     implicit "=" [work.e(rtl).process#1.f.r5, work.e(rtl).process#1.f.r5 return std.standard.boolean]
-- CHECK-NEXT:     implicit "/=" [work.e(rtl).process#1.f.r5, work.e(rtl).process#1.f.r5 return std.standard.boolean]
-- CHECK-NEXT:     implicit "<" [work.e(rtl).process#1.f.r5, work.e(rtl).process#1.f.r5 return std.standard.boolean]
-- CHECK-NEXT:     implicit "<=" [work.e(rtl).process#1.f.r5, work.e(rtl).process#1.f.r5 return std.standard.boolean]
-- CHECK-NEXT:     implicit ">" [work.e(rtl).process#1.f.r5, work.e(rtl).process#1.f.r5 return std.standard.boolean]
-- CHECK-NEXT:     implicit ">=" [work.e(rtl).process#1.f.r5, work.e(rtl).process#1.f.r5 return std.standard.boolean]
-- CHECK-NEXT:     implicit minimum [work.e(rtl).process#1.f.r5, work.e(rtl).process#1.f.r5 return work.e(rtl).process#1.f.r5]
-- CHECK-NEXT:     implicit maximum [work.e(rtl).process#1.f.r5, work.e(rtl).process#1.f.r5 return work.e(rtl).process#1.f.r5]
-- CHECK-NEXT:     implicit to_string [work.e(rtl).process#1.f.r5 return std.standard.string]
-- CHECK-NEXT:     implicit "+" [work.e(rtl).process#1.f.r5, work.e(rtl).process#1.f.r5 return work.e(rtl).process#1.f.r5]
-- CHECK-NEXT:     implicit "-" [work.e(rtl).process#1.f.r5, work.e(rtl).process#1.f.r5 return work.e(rtl).process#1.f.r5]
-- CHECK-NEXT:     implicit "+" [work.e(rtl).process#1.f.r5 return work.e(rtl).process#1.f.r5]
-- CHECK-NEXT:     implicit "-" [work.e(rtl).process#1.f.r5 return work.e(rtl).process#1.f.r5]
-- CHECK-NEXT:     implicit "abs" [work.e(rtl).process#1.f.r5 return work.e(rtl).process#1.f.r5]
-- CHECK-NEXT:     implicit "*" [work.e(rtl).process#1.f.r5, work.e(rtl).process#1.f.r5 return work.e(rtl).process#1.f.r5]
-- CHECK-NEXT:     implicit "/" [work.e(rtl).process#1.f.r5, work.e(rtl).process#1.f.r5 return work.e(rtl).process#1.f.r5]
-- CHECK-NEXT:     implicit "mod" [work.e(rtl).process#1.f.r5, work.e(rtl).process#1.f.r5 return work.e(rtl).process#1.f.r5]
-- CHECK-NEXT:     implicit "rem" [work.e(rtl).process#1.f.r5, work.e(rtl).process#1.f.r5 return work.e(rtl).process#1.f.r5]
-- CHECK-NEXT:     implicit "**" [work.e(rtl).process#1.f.r5, std.standard.integer return work.e(rtl).process#1.f.r5]
-- CHECK-NEXT: t.vhd:83..84: error[DT0306]: type a is incomplete here: before its full declaration it may only be the designated type of an access type
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is end;
architecture rtl of e is
  type a;
  type lb is array (0 to 1) of a;
  type a is array (0 to 1) of lb;
begin
  process
    subtype s4 is lb;
    type r4 is range 0 to s4'length;
    function f return natural is
      subtype s5 is lb;
      type r5 is range 0 to s5'length;
    begin
      return 0;
    end;
  begin
    wait;
  end process;
end;
