-- A name in a called subprogram can go by what the subprogram, or a process or
-- subprogram around it, declares. A constant with a locally static value is
-- static (LRM 9.4.2 b), and so is the length of a subtype, which is no object
-- (9.4.3 k, 14.6). A constant with another value and a function are elaborated
-- by the call, so an index with one is not static (9.4.3) and the longest
-- static prefix ends before it (8.1). An alias denotes what its name does
-- (6.6.2). A length that a parameter decides is not known.
-- RUN: downto elab --top work.e t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: plain: process
-- CHECK-NEXT: sensitivity all: v(2)
-- CHECK-NOT: ,
-- CHECK-NEXT: drives
-- CHECK: of_generic: process
-- CHECK-NEXT: sensitivity all: v
-- CHECK-NOT: (
-- CHECK-NOT: ,
-- CHECK-NEXT: drives
-- CHECK: of_parameter: process
-- CHECK-NEXT: sensitivity all: v
-- CHECK-NOT: (
-- CHECK-NOT: ,
-- CHECK-NEXT: drives
-- CHECK: of_subtype: process
-- CHECK-NEXT: sensitivity all: v
-- CHECK-NOT: (
-- CHECK-NOT: ,
-- CHECK-NEXT: drives
-- CHECK: of_function: process
-- CHECK-NEXT: sensitivity all: v
-- CHECK-NOT: (
-- CHECK-NOT: ,
-- CHECK-NEXT: drives
-- CHECK: length: process
-- CHECK-NEXT: sensitivity all: v(4)
-- CHECK-NOT: ,
-- CHECK-NEXT: drives
-- CHECK: length_of_generic: process
-- CHECK-NEXT: sensitivity all: v(5)
-- CHECK-NOT: ,
-- CHECK-NEXT: drives
-- CHECK: length_of_parameter: process
-- CHECK-NEXT: sensitivity all: ?
-- CHECK-NOT: ,
-- CHECK-NEXT: drives
-- CHECK: alias_of_whole: process
-- CHECK-NEXT: sensitivity all: v(6)
-- CHECK-NOT: ,
-- CHECK-NEXT: drives
-- CHECK: alias_of_slice: process
-- CHECK-NEXT: sensitivity all: v(2), v(1)
-- CHECK-NOT: ,
-- CHECK-NEXT: drives
-- CHECK: alias_of_alias: process
-- CHECK-NEXT: sensitivity all: v(3)
-- CHECK-NOT: ,
-- CHECK-NEXT: drives
-- CHECK: alias_not_static: process
-- CHECK-NEXT: sensitivity all: v(2 to 5)
-- CHECK-NOT: ,
-- CHECK-NEXT: drives
-- CHECK: nested: process
-- CHECK-NEXT: sensitivity all: v(3), v(6)
-- CHECK-NOT: ,
-- CHECK-NEXT: drives
-- CHECK: of_process: process
-- CHECK-NEXT: sensitivity all: v(4), w(1), v(5)
-- CHECK-NOT: ,
-- CHECK-NEXT: constant k
-- CHECK: again: process
-- CHECK-NEXT: sensitivity all: v(2), v(6)
-- CHECK-NOT: ,
-- CHECK-NEXT: drives
-- CHECK-NOT: sensitivity
-- CHECK-NOT: error
-- FILE: t.vhd
entity e is
  generic (n : natural := 4);
  port (v : in bit_vector(0 to 7); y : out bit_vector(0 to 15));
end entity;
architecture x of e is
  impure function lit return bit is
    constant k : natural := 2;
  begin
    return v(k);
  end function;
  impure function gen return bit is
    constant k : natural := n;
  begin
    return v(k);
  end function;
  impure function par (p : natural) return bit is
    constant k : natural := p;
  begin
    return v(k);
  end function;
  impure function sub return bit is
    constant k : natural range 0 to n := 2;
  begin
    return v(k);
  end function;
  impure function fun return bit is
    function two return natural is begin return 2; end function;
  begin
    return v(two);
  end function;
  impure function len return bit is
    subtype st is bit_vector(0 to 3);
  begin
    return v(st'length);
  end function;
  impure function len_gen return bit is
    subtype st is bit_vector(0 to n);
  begin
    return v(st'length);
  end function;
  impure function len_par (p : natural) return bit is
    subtype st is bit_vector(0 to p);
  begin
    return v(st'length);
  end function;
  impure function whole return bit is
    alias w : bit_vector(7 downto 0) is v;
  begin
    return w(1);
  end function;
  impure function slice return bit is
    alias w : bit_vector(4 downto 0) is v(1 to 5);
  begin
    return w(3) or w(n);
  end function;
  impure function chain return bit is
    alias w is v(2 to 5);
    alias z : bit is w(3);
  begin
    return z;
  end function;
  impure function moving (i : natural) return bit is
    alias w is v(2 to 5);
  begin
    return w(i);
  end function;
  impure function outer return bit is
    constant k : natural := 3;
    alias w : bit_vector(7 downto 0) is v;
    impure function inner return bit is
      constant j : natural := 1;
    begin
      return v(k) or w(j);
    end function;
  begin
    return inner;
  end function;
begin
  plain : process (all) begin y(0) <= lit; end process;
  of_generic : process (all) begin y(1) <= gen; end process;
  of_parameter : process (all) begin y(2) <= par(1); end process;
  of_subtype : process (all) begin y(3) <= sub; end process;
  of_function : process (all) begin y(4) <= fun; end process;
  length : process (all) begin y(5) <= len; end process;
  length_of_generic : process (all) begin y(6) <= len_gen; end process;
  length_of_parameter : process (all) begin y(7) <= len_par(1); end process;
  alias_of_whole : process (all) begin y(8) <= whole; end process;
  alias_of_slice : process (all) begin y(9) <= slice; end process;
  alias_of_alias : process (all) begin y(10) <= chain; end process;
  alias_not_static : process (all) begin y(11) <= moving(1); end process;
  nested : process (all) begin y(12) <= outer; end process;
  of_process : process (all)
    constant k : natural := n;
    alias w : bit_vector(7 downto 0) is v;
    subtype st is bit_vector(0 to n);
    impure function f return bit is
    begin
      return v(k) or w(1) or v(st'length);
    end function;
  begin
    y(13) <= f;
  end process;
  again : process (all) begin y(14) <= lit or whole; end process;
end architecture;
