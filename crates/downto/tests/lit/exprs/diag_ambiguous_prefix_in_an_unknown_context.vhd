-- An operand of an expression that has already failed is typed without a
-- required type. The interpretations of the prefix of a record element or of
-- .all that such a context leaves open are not reported as ambiguous.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK:   {{[0-9.]+}} f(h.s) : error
-- CHECK-NEXT:   {{[0-9.]+}} h.s : deferred (context)
-- CHECK-NEXT:   {{[0-9.]+}} h : deferred (context)
-- CHECK: error[DT0315]: no visible function f accepts string
-- CHECK-NEXT: error[DT0315]: no visible function f accepts r1
-- CHECK-NOT: error
-- FILE: t.vhd
entity e is end entity;
architecture a of e is
  type r1 is record
    s : string(1 to 3);
  end record;
  type r2 is record
    s : string(1 to 3);
  end record;
  type a1 is access r1;
  type a2 is access r1;
begin
  process
    function f(x : integer) return integer is begin return x; end function;
    impure function h return r1 is begin return (s => "abc"); end function;
    impure function h return r2 is begin return (s => "abc"); end function;
    impure function k return a1 is begin return null; end function;
    impure function k return a2 is begin return null; end function;
    variable c : integer;
  begin
    c := f(h.s);
    c := f(k.all);
    wait;
  end process;
end architecture;
