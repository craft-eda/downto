-- A process is a parent of the subprograms it calls, and of those that these
-- call (LRM 4.3), so the set of `all` has the signals that their statements
-- read, wherever they are declared (11.3): after the names in the statements
-- of the process, those of each subprogram in the order of the calls. A call
-- counts in the declarative part of a process too, as an operator, through an
-- alias, in the actual of another call and as a conversion in a formal part.
-- Subprograms that call each other end. An alias that a subprogram declares is
-- one for the signal it denotes. What a declarative part of a subprogram reads, what a
-- subprogram that is not called reads, and formal signal parameters add
-- nothing.
-- RUN: downto elab --top work.e t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK:   one: process
-- CHECK-NEXT:     sensitivity all: a, b
-- CHECK-NEXT:     drives
-- CHECK:   through: process
-- CHECK-NEXT:     sensitivity all: c, s, a, b
-- CHECK-NEXT:     drives
-- CHECK:   declared: process
-- CHECK-NEXT:     sensitivity all: a, b
-- CHECK-NEXT:     variable
-- CHECK:   operator: process
-- CHECK-NEXT:     sensitivity all: a, c, t
-- CHECK-NEXT:     drives
-- CHECK:   aliased: process
-- CHECK-NEXT:     sensitivity all: a, b
-- CHECK-NEXT:     drives
-- CHECK:   nested: process
-- CHECK-NEXT:     sensitivity all: s, a, b
-- CHECK-NEXT:     drives
-- CHECK:   formal: process
-- CHECK-NEXT:     sensitivity all: s
-- CHECK-NEXT:     variable
-- CHECK:   mutual: process
-- CHECK-NEXT:     sensitivity all: t, s
-- CHECK:   signals: process
-- CHECK-NEXT:     sensitivity all: c, v(1), s'delayed
-- CHECK:   declarations: process
-- CHECK-NEXT:     sensitivity all: v(2)
-- CHECK-NEXT:     drives
-- CHECK:   own: process
-- CHECK-NEXT:     sensitivity all: t, v(3)
-- CHECK:   indexed: process
-- CHECK-NEXT:     sensitivity all: v(2), v, i, w
-- CHECK-NEXT:     drives
-- CHECK-NOT: sensitivity
-- FILE: t.vhd
entity e is
  generic (n : natural := 3);
  port (a, b, c : in bit; v : in bit_vector(0 to 7); y : out bit_vector(0 to 15));
end entity;
architecture x of e is
  signal s, t : bit;
  signal i : natural;
  alias w : bit is v(n);
  impure function f return bit is begin return a and b; end function;
  impure function g return bit is begin return s or f; end function;
  impure function "xor" (l, r : bit) return bit is begin return t; end function;
  alias h is f [return bit];
  impure function same (z : bit) return bit is
    variable k : bit := s;
  begin
    return z;
  end function;
  impure function conv (z : bit) return bit is begin return s; end function;
  procedure set (o : out bit) is begin o := '1'; end procedure;
  procedure p2 (k : integer);
  procedure p1 (k : integer) is
    variable l : bit;
  begin
    l := t;
    p2(k);
  end procedure;
  procedure p2 (k : integer) is
    variable l : bit;
  begin
    l := s;
    if k > 0 then
      p1(k - 1);
    end if;
  end procedure;
  procedure sig (signal z : in bit) is
    alias zz : bit is z;
    variable l : bit;
    procedure inner is begin l := z or zz or v(1) or s'delayed; end procedure;
  begin
    inner;
  end procedure;
  impure function local return bit is
    alias z : bit is v(2);
    alias zz : bit is z;
    variable l : bit := a;
  begin
    return zz;
  end function;
  impure function parts return bit is
  begin
    return v(2) or v(i) or w;
  end function;
begin
  one : process (all) begin y(0) <= f; end process;
  through : process (all) begin y(1) <= g or c; end process;
  declared : process (all)
    variable k : bit := f;
  begin
    null;
  end process;
  operator : process (all) begin y(2) <= a xor c; end process;
  aliased : process (all) begin y(3) <= h; end process;
  nested : process (all) begin y(4) <= same(z => g); end process;
  formal : process (all)
    variable k : bit;
  begin
    set(conv(o) => k);
  end process;
  mutual : process (all) begin p1(3); end process;
  signals : process (all) begin sig(c); end process;
  declarations : process (all) begin y(5) <= local; end process;
  own : process (all)
    procedure never is variable k : bit; begin k := g; end procedure;
    procedure once is variable k : bit; begin k := t or v(3); end procedure;
  begin
    once;
  end process;
  indexed : process (all) begin y(6) <= parts; end process;
end architecture;
