-- RUN: downto types --overloads k t.vhd | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: overloads k
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: function work.e(a).pr.k : [std.standard.integer return std.standard.integer]
-- CHECK-NEXT: parameter work.e(a).pr.k.x : std.standard.integer
-- CHECK-NEXT: procedure work.e(a).pr.run : []
-- CHECK-NEXT: overloads k in work.e(a).pr
-- CHECK-NEXT: visible work.e(a).pr.k [std.standard.integer return std.standard.integer]
-- CHECK-NEXT: overloads k in work.e(a).pr.k
-- CHECK-NEXT: visible work.e(a).pr.k [std.standard.integer return std.standard.integer]
-- CHECK-NEXT: function work.e(a).pr.run.k : [std.standard.integer return std.standard.integer]
-- CHECK-NEXT: parameter work.e(a).pr.run.k.x : std.standard.integer
-- CHECK-NEXT: variable work.e(a).pr.run.v : std.standard.integer
-- CHECK-NEXT: overloads k in work.e(a).pr.run
-- CHECK-NEXT: hidden work.e(a).pr.k [std.standard.integer return std.standard.integer] by work.e(a).pr.run.k
-- CHECK-NEXT: visible work.e(a).pr.run.k [std.standard.integer return std.standard.integer]
-- CHECK-NEXT: overloads k in work.e(a).pr.run.k
-- CHECK-NEXT: hidden work.e(a).pr.k [std.standard.integer return std.standard.integer] by work.e(a).pr.run.k
-- CHECK-NEXT: visible work.e(a).pr.run.k [std.standard.integer return std.standard.integer]
-- CHECK-NEXT: overloads k
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is end;
architecture a of e is
begin
  pr : process
    function k(x : integer) return integer is begin return x; end function;
    procedure run is
      function k(x : integer) return integer is begin return -x; end function;
      variable v : integer;
    begin
      v := k(1);
    end procedure;
  begin
    run;
    wait;
  end process;
end;
