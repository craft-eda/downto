-- Functions whose profiles have errors are declarations of their own, which a
-- number tells apart in a design (DS-3). The body that completes a declaration
-- is not another one (LRM 4.3), and what a body declares is found below the one
-- it belongs to.
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: attribute work.top(rtl).m of work.top(rtl).f[?] : type 0 = 2 at
-- CHECK-NEXT: attribute work.top(rtl).m of work.top(rtl).f[?]#2 : type 0 = 2 at
-- CHECK-NEXT: attribute work.top(rtl).m of work.top(rtl).f[?]#3 : type 0 = 2 at
-- CHECK-NOT: attribute work
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0206]: missing is not declared
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0206]: missing is not declared
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0206]: absent is not declared
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0202]: missing is not declared in library work
-- CHECK-NOT: error
-- FILE: t.vhd
entity top is
end entity;
architecture rtl of top is
  attribute m : integer;
  function f (a : missing) return bit;
  function f (a : missing) return bit is
  begin
    return a;
  end function;
  function f (a : absent) return bit is
  begin
    return '1';
  end function;
  function f (a : work.missing) return bit is
  begin
    return '1';
  end function;
  attribute m of f : function is 2;
begin
end architecture;
