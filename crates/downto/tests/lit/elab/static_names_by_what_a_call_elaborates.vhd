-- An index with a constant that a subprogram declares is static where the
-- constant is locally static (LRM 9.4.2 b), as by a user-defined attribute with
-- a locally static value (9.4.2 h) and by a generic that the header of its
-- package maps to one (9.4.2 c). The value of these is not known here, so the
-- set has an unknown and there is no drives line, not the signal as a whole. By
-- a value that is only globally static the call elaborates the constant (14.6),
-- so it is not static, and nor is a subtype whose bounds have such a constant
-- (9.4.3): the longest static prefix ends before it (8.1). A locally static
-- subtype is static, and an alias of a generic denotes that (9.4.3 f). What
-- holds in every instance of a generic subprogram is known without it.
-- RUN: downto elab --top work.e t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: p: process
-- CHECK-NEXT: drives r1
-- CHECK-NOT: (
-- CHECK-NEXT: drives r2(1 to 2)
-- CHECK-NEXT: drives t
-- CHECK-NOT: (
-- CHECK-NEXT: _p{{[0-9]+}}: assignment
-- CHECK-NEXT: drives s(0)
-- CHECK: by_attribute: process
-- CHECK-NEXT: sensitivity all: ?
-- CHECK-NEXT: drives
-- CHECK: by_length: process
-- CHECK-NEXT: sensitivity all: ?
-- CHECK-NEXT: drives
-- CHECK: by_global_attribute: process
-- CHECK-NEXT: sensitivity all: v
-- CHECK-NOT: (
-- CHECK-NOT: ,
-- CHECK-NEXT: drives
-- CHECK: by_mapped_generic: process
-- CHECK-NEXT: sensitivity all: ?
-- CHECK-NEXT: drives
-- CHECK: by_range: process
-- CHECK-NEXT: sensitivity all: v
-- CHECK-NOT: (
-- CHECK-NOT: ,
-- CHECK-NEXT: drives
-- CHECK: by_subtype: process
-- CHECK-NEXT: sensitivity all: v
-- CHECK-NOT: (
-- CHECK-NOT: ,
-- CHECK-NEXT: drives
-- CHECK: by_subtype_of_subtype: process
-- CHECK-NEXT: sensitivity all: v
-- CHECK-NOT: (
-- CHECK-NOT: ,
-- CHECK-NEXT: drives
-- CHECK: by_local_subtype: process
-- CHECK-NEXT: sensitivity all: v(1 to 2)
-- CHECK-NOT: ,
-- CHECK-NEXT: drives
-- CHECK: by_alias: process
-- CHECK-NEXT: sensitivity all: v(1)
-- CHECK-NOT: ,
-- CHECK-NEXT: drives
-- CHECK: in_generic_subprogram: process
-- CHECK-NEXT: sensitivity all: v
-- CHECK-NOT: (
-- CHECK-NOT: ,
-- CHECK-NEXT: drives
-- CHECK: by_generic_of_subprogram: process
-- CHECK-NEXT: sensitivity all: ?
-- CHECK-NEXT: drives
-- CHECK-NOT: sensitivity
-- CHECK-NOT: error
-- FILE: t.vhd
entity e is
  generic (n : natural := 1);
end entity;
architecture x of e is
  signal r1, r2, s, t, v : bit_vector(0 to 7);
  signal o : bit_vector(0 to 10);
  attribute ua : integer;
  attribute ub : integer;
  attribute ua of v : signal is 3;
  attribute ub of v : signal is n;
  package pm is
    generic (n : integer);
    generic map (n => 5);
    signal own : bit_vector(0 to 7);
    impure function f return bit;
  end package;
  package body pm is
    impure function f return bit is
      constant k : integer := n;
    begin
      return own(k);
    end function;
  end package body;
  impure function attribute_of return bit is
    constant k : integer := v'ua;
  begin
    return v(k);
  end function;
  impure function length_of return bit is
    subtype st is bit_vector(0 to v'ua);
    constant k : integer := st'length;
  begin
    return v(k);
  end function;
  impure function global_attribute_of return bit is
    constant k : integer := v'ub;
  begin
    return v(k);
  end function;
  impure function range_of return bit_vector is
    constant k : natural := 2;
  begin
    return v(1 to k + n);
  end function;
  impure function subtype_of return bit_vector is
    constant k : natural := 2;
    subtype ir is natural range 1 to k + n;
  begin
    return v(ir);
  end function;
  impure function subtype_of_subtype_of return bit_vector is
    constant k : natural := 2;
    subtype ir is natural range 1 to k + n;
    subtype jr is ir;
  begin
    return v(jr);
  end function;
  impure function local_subtype_of return bit_vector is
    constant k : natural := 2;
    subtype ir is natural range 1 to k;
  begin
    return v(ir);
  end function;
  impure function alias_of return bit is
    alias k : natural is n;
  begin
    return v(k);
  end function;
  impure function in_shared generic (m : integer) return bit is
    constant k : integer := n;
  begin
    return v(k);
  end function;
  impure function shared_by_generic generic (m : integer) return bit is
    constant k : integer := m;
  begin
    return v(k);
  end function;
  function one is new in_shared generic map (m => 1);
  function by_one is new shared_by_generic generic map (m => 1);
begin
  p : process
    procedure by_attribute is
      constant k : integer := v'ua;
    begin
      s(k) <= '1';
    end procedure;
    procedure by_subtype is
      constant k : natural := 2;
      subtype ir is natural range 1 to k + n;
    begin
      r1(ir) <= "111";
    end procedure;
    procedure by_local_subtype is
      constant k : natural := 2;
      subtype ir is natural range 1 to k;
    begin
      r2(ir) <= "11";
    end procedure;
    procedure by_global_attribute is
      constant k : integer := v'ub;
    begin
      t(k) <= '1';
    end procedure;
  begin
    by_attribute;
    by_subtype;
    by_local_subtype;
    by_global_attribute;
    wait;
  end process;
  s(0) <= '1';
  by_attribute : process (all) begin o(0) <= attribute_of; end process;
  by_length : process (all) begin o(8) <= length_of; end process;
  by_global_attribute : process (all) begin o(1) <= global_attribute_of; end process;
  by_mapped_generic : process (all) begin o(2) <= pm.f; end process;
  by_range : process (all) begin o(3) <= xor range_of; end process;
  by_subtype : process (all) begin o(4) <= xor subtype_of; end process;
  by_subtype_of_subtype : process (all) begin o(5) <= xor subtype_of_subtype_of; end process;
  by_local_subtype : process (all) begin o(6) <= xor local_subtype_of; end process;
  by_alias : process (all) begin o(7) <= alias_of; end process;
  in_generic_subprogram : process (all) begin o(9) <= one; end process;
  by_generic_of_subprogram : process (all) begin o(10) <= by_one; end process;
end architecture;
