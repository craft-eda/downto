-- Exit and next take an optional loop label, then an optional condition after
-- `when`; a condition that is a simple name, selected name, function call or
-- parenthesised name denotes a value, never the label (LRM 10.11, 10.12).
-- RUN: downto bind e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 42..43 e -> work.e@entity
-- CHECK-NEXT: 79..86 boolean -> std.standard.boolean@type
-- CHECK-NEXT: 119..126 integer -> std.standard.integer@type
-- CHECK-NEXT: 135..142 boolean -> std.standard.boolean@type
-- CHECK-NEXT: 165..166 x -> work.e(a).f.x@parameter
-- CHECK-NEXT: 224..231 boolean -> std.standard.boolean@type
-- CHECK-NEXT: 250..253 rec -> work.e(a).rec@type
-- CHECK-NEXT: 272..279 integer -> std.standard.integer@type
-- CHECK-NEXT: 352..357 inner -> work.e(a).process#1.inner@label
-- CHECK-NEXT: 377..381 done -> work.e(a).process#1.done@variable
-- CHECK-NEXT: 396..401 inner -> work.e(a).process#1.inner@label
-- CHECK-NEXT: 407..411 done -> work.e(a).process#1.done@variable
-- CHECK-NEXT: 426..431 outer -> work.e(a).process#1.outer@label
-- CHECK-NEXT: 437..438 r -> work.e(a).process#1.r@variable
-- CHECK-NEXT: 439..443 done -> deferred(field)
-- CHECK-NEXT: 463..464 f -> work.e(a).f@function
-- CHECK-NEXT: 465..466 n -> work.e(a).process#1.n@variable
-- CHECK-NEXT: 488..492 done -> work.e(a).process#1.done@variable
-- CHECK-NEXT: 522..527 outer -> work.e(a).process#1.outer@label
-- CHECK-NEXT: 547..551 done -> work.e(a).process#1.done@variable
-- CHECK-NEXT: 566..571 inner -> work.e(a).process#1.inner@label
-- CHECK-NEXT: 577..581 done -> work.e(a).process#1.done@variable
-- CHECK-NEXT: 596..601 outer -> work.e(a).process#1.outer@label
-- CHECK-NEXT: 607..608 r -> work.e(a).process#1.r@variable
-- CHECK-NEXT: 609..613 done -> deferred(field)
-- CHECK-NEXT: 633..634 f -> work.e(a).f@function
-- CHECK-NEXT: 635..636 n -> work.e(a).process#1.n@variable
-- CHECK-NEXT: 658..662 done -> work.e(a).process#1.done@variable
-- CHECK-NOT: error
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  type rec is record
    done : boolean;
  end record;
  function f(x : integer) return boolean is
  begin
    return x > 2;
  end function;
begin
  process
    variable done : boolean;
    variable r : rec;
    variable n : integer;
  begin
    outer : loop
      inner : loop
        exit;
        exit inner;
        exit when done;
        exit inner when done;
        exit outer when r.done;
        exit when f(n);
        exit when (done);
        next;
        next outer;
        next when done;
        next inner when done;
        next outer when r.done;
        next when f(n);
        next when (done);
      end loop inner;
    end loop outer;
    wait;
  end process;
end architecture;
