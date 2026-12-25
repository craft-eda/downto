-- The actual of a package instance declared in a function calls the function,
-- which would elaborate the instance again without end (LRM 14.6). downto
-- elaborates it once, so elaboration ends, its constant k has no value, and the
-- other constants of the architecture have theirs.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(t)
-- CHECK-NEXT:   generic n : natural = 3
-- CHECK-NEXT:   constant c : ?
-- CHECK-NEXT:   constant d : natural = 2
-- CHECK-NEXT: t.vhd:380..384: warning[DT0470]: k is read, but it is of a package instance declared in a subprogram, which each call elaborates (LRM 14.6): downto elaborates it once, without the parameters and variables of the call, and that gives it no value, in the call of f (in instance :top)
-- CHECK-NEXT: t.vhd:333..336: note: reported here
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package g is
  generic (w : natural);
  constant k : natural := w * 2;
end package;
entity top is
  generic (n : natural := 3);
end entity;
architecture t of top is
  function f(x : natural) return natural is
    package q is new work.g generic map (w => n + f(0));
  begin
    if x = 0 then
      return q.k;
    end if;
    return q.k;
  end function;
  constant c : natural := f(1);
  constant d : natural := 2;
begin
end architecture;
