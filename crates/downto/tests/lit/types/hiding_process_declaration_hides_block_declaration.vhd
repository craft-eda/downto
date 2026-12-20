-- A process in a block is an inner region of the block: its declaration
-- hides the block's homograph, which hides the architecture's.
-- RUN: downto types --overloads h t.vhd | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: overloads h
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: function work.e(a).h : [std.standard.bit return std.standard.bit]
-- CHECK-NEXT: parameter work.e(a).h.x : std.standard.bit
-- CHECK-NEXT: function work.e(a).b.h : [std.standard.bit return std.standard.bit]
-- CHECK-NEXT: parameter work.e(a).b.h.x : std.standard.bit
-- CHECK-NEXT: function work.e(a).b.pr.h : [std.standard.bit return std.standard.bit]
-- CHECK-NEXT: parameter work.e(a).b.pr.h.x : std.standard.bit
-- CHECK-NEXT: variable work.e(a).b.pr.v : std.standard.bit
-- CHECK-NEXT: overloads h in work.e(a).b.pr
-- CHECK-NEXT: hidden work.e(a).b.h [std.standard.bit return std.standard.bit] by work.e(a).b.pr.h
-- CHECK-NEXT: hidden work.e(a).h [std.standard.bit return std.standard.bit] by work.e(a).b.pr.h
-- CHECK-NEXT: visible work.e(a).b.pr.h [std.standard.bit return std.standard.bit]
-- CHECK-NEXT: overloads h in work.e(a).b.pr.h
-- CHECK-NEXT: hidden work.e(a).b.h [std.standard.bit return std.standard.bit] by work.e(a).b.pr.h
-- CHECK-NEXT: hidden work.e(a).h [std.standard.bit return std.standard.bit] by work.e(a).b.pr.h
-- CHECK-NEXT: visible work.e(a).b.pr.h [std.standard.bit return std.standard.bit]
-- CHECK-NEXT: overloads h in work.e(a).h
-- CHECK-NEXT: visible work.e(a).h [std.standard.bit return std.standard.bit]
-- CHECK-NEXT: overloads h in work.e(a).b.h
-- CHECK-NEXT: hidden work.e(a).h [std.standard.bit return std.standard.bit] by work.e(a).b.h
-- CHECK-NEXT: visible work.e(a).b.h [std.standard.bit return std.standard.bit]
-- CHECK-NEXT: overloads h
-- CHECK-NEXT: visible work.e(a).h [std.standard.bit return std.standard.bit]
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is end;
architecture a of e is
  function h(x : bit) return bit is begin return x; end function;
begin
  b : block
    function h(x : bit) return bit is begin return not x; end function;
  begin
    pr : process
      function h(x : bit) return bit is begin return '0'; end function;
      variable v : bit;
    begin
      v := h('1');
      wait;
    end process;
  end block;
end;
