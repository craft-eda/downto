-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 1: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 2: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 3: t = work.top(rtl).g.p.t enumeration (a, b) range a to b
-- CHECK-NEXT: type 4: work.top(rtl).g.p.t enumeration (a, b) range a to b
-- CHECK-NEXT: type 5: std.standard.boolean enumeration (false, true) range false to true
-- CHECK-NEXT: port i : in type 0, unresolved at
-- CHECK-NEXT: port o : out type 0, unresolved at
-- CHECK-NEXT: block 1 g in 0: for generate, k : type 1 = 1 at
-- CHECK-NEXT: signal s : type 0, unresolved at
-- CHECK-NEXT: constant w of work.top(rtl).g.p : type 2 = 6 at
-- CHECK-NEXT: block 2 g in 0: for generate, k : type 1 = 2 at
-- CHECK-NEXT: signal s : type 0, unresolved at
-- CHECK-NEXT: constant w of work.top(rtl).g.p : type 2 = 7 at
-- CHECK-NEXT: process in block 0: assignment on i at
-- CHECK-NEXT: o <= i
-- CHECK-NEXT: process in block 1: assignment on i at
-- CHECK-NEXT: s <= subprogram 2(i) : type 0
-- CHECK-NEXT: process in block 2: assignment on i at
-- CHECK-NEXT: s <= subprogram 5(i) : type 0
-- CHECK-NEXT: subprogram 0: function work.top(rtl).g.p(body).f[std.standard.integer return std.standard.integer].q(body).f[std.standard.integer return std.standard.integer].r.h[std.standard.integer, work.top(rtl).g.gp.t return std.standard.integer] return type 0 in subprogram 1 at
-- CHECK-NEXT: parameter m : constant in type 0 at
-- CHECK-NEXT: parameter z : constant in type 3 at
-- CHECK-NEXT: if (z = a) : type 5
-- CHECK-NEXT: return value m
-- CHECK-NEXT: return value (((m + 30) + 16) + 6) : type 1
-- CHECK-NEXT: subprogram 1: function work.top(rtl).g.p(body).f[std.standard.integer return std.standard.integer].q.f[std.standard.integer return std.standard.integer] return type 0 in subprogram 2 at
-- CHECK-NEXT: parameter n : constant in type 0 at
-- CHECK-NEXT: constant u of work.top(rtl).g.p(body).f[std.standard.integer return std.standard.integer].q(body).f[std.standard.integer return std.standard.integer].r : type 2 = 30 at
-- CHECK-NEXT: return value subprogram 0(n, b) : type 0
-- CHECK-NEXT: subprogram 2: function work.top(rtl).g.p.f[std.standard.integer return std.standard.integer] return type 0 in block 1 at
-- CHECK-NEXT: parameter n : constant in type 0 at
-- CHECK-NEXT: constant v of work.top(rtl).g.p(body).f[std.standard.integer return std.standard.integer].q : type 2 = 16 at
-- CHECK-NEXT: constant y of work.top(rtl).g.p(body).f[std.standard.integer return std.standard.integer].q : type 3 = b at
-- CHECK-NEXT: return value subprogram 1(n) : type 0
-- CHECK-NEXT: subprogram 3: function work.top(rtl).g.p(body).f[std.standard.integer return std.standard.integer].q(body).f[std.standard.integer return std.standard.integer].r.h[std.standard.integer, work.top(rtl).g.gp.t return std.standard.integer] return type 0 in subprogram 4 at
-- CHECK-NEXT: parameter m : constant in type 0 at
-- CHECK-NEXT: parameter z : constant in type 3 at
-- CHECK-NEXT: if (z = a) : type 5
-- CHECK-NEXT: return value m
-- CHECK-NEXT: return value (((m + 30) + 17) + 7) : type 1
-- CHECK-NEXT: subprogram 4: function work.top(rtl).g.p(body).f[std.standard.integer return std.standard.integer].q.f[std.standard.integer return std.standard.integer] return type 0 in subprogram 5 at
-- CHECK-NEXT: parameter n : constant in type 0 at
-- CHECK-NEXT: constant u of work.top(rtl).g.p(body).f[std.standard.integer return std.standard.integer].q(body).f[std.standard.integer return std.standard.integer].r : type 2 = 30 at
-- CHECK-NEXT: return value subprogram 3(n, b) : type 0
-- CHECK-NEXT: subprogram 5: function work.top(rtl).g.p.f[std.standard.integer return std.standard.integer] return type 0 in block 2 at
-- CHECK-NEXT: parameter n : constant in type 0 at
-- CHECK-NEXT: constant v of work.top(rtl).g.p(body).f[std.standard.integer return std.standard.integer].q : type 2 = 17 at
-- CHECK-NEXT: constant y of work.top(rtl).g.p(body).f[std.standard.integer return std.standard.integer].q : type 3 = b at
-- CHECK-NEXT: return value subprogram 4(n) : type 0
-- CHECK-NOT: warning

-- FILE: t.vhd
entity top is port (i : in integer; o : out integer); end entity;
architecture rtl of top is
begin
  g : for k in 1 to 2 generate
    signal s : integer;
    package gp is
      generic (w : natural);
      type t is (a, b);
      function f(n : integer) return integer;
    end package;
    package body gp is
      package gq is
        generic (v : natural);
        constant y : t := b;
        function f(n : integer) return integer;
      end package;
      package body gq is
        function f(n : integer) return integer is
          package gr is
            generic (u : natural);
            function h(m : integer; z : t) return integer;
          end package;
          package body gr is
            function h(m : integer; z : t) return integer is
            begin
              if z = a then return m; end if;
              return m + u + v + w;
            end;
          end package body;
          package r is new gr generic map (u => 30);
        begin
          return r.h(n, y);
        end;
      end package body;
      function f(n : integer) return integer is
        package q is new gq generic map (v => w + 10);
      begin
        return q.f(n);
      end;
    end package body;
    package p is new gp generic map (w => k + 5);
  begin
    s <= p.f(i);
  end generate;
  o <= i;
end architecture;
