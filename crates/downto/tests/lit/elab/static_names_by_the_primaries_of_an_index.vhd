-- The primaries of an index decide whether it is static, not what they name
-- further on (LRM 9.4.3). A conversion or qualified expression with a locally
-- static subtype and operand is a locally static primary, whatever the bounds of
-- the subtype name, and so is a locally static expression in parentheses (9.4.2
-- i to k). An operator only has to denote a pure function, also one that the
-- subprogram declares. A constant, a function that is called and a subtype whose
-- bounds have such a constant are elaborated by the call (14.6), and an impure
-- operator is not static: the longest static prefix ends before these (8.1).
-- Whether a subtype that is locally static by a constant of the call is globally
-- static too is not said, so there the result is not known.
-- RUN: downto elab --top work.e t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: p: process
-- CHECK-NEXT: drives converted(3)
-- CHECK-NEXT: drives qualified(3)
-- CHECK-NEXT: drives enclosed(3)
-- CHECK-NEXT: drives attributed(3)
-- CHECK-NEXT: drives operator(4)
-- CHECK-NEXT: drives operand
-- CHECK-NOT: (
-- CHECK-NEXT: drives open_mark
-- CHECK-NOT: (
-- CHECK-NEXT: drives impure_operator
-- CHECK-NOT: (
-- CHECK-NEXT: drives called
-- CHECK-NOT: (
-- CHECK-NEXT: drives called_operator
-- CHECK-NOT: (
-- CHECK-NEXT: drives ?
-- CHECK-NEXT: _p{{[0-9]+}}: assignment
-- CHECK-NEXT: drives converted(0)
-- CHECK: of_converted: process
-- CHECK-NEXT: sensitivity all: v(3)
-- CHECK-NEXT: drives
-- CHECK: of_qualified: process
-- CHECK-NEXT: sensitivity all: v(3)
-- CHECK-NEXT: drives
-- CHECK: of_enclosed: process
-- CHECK-NEXT: sensitivity all: v(3)
-- CHECK-NEXT: drives
-- CHECK: of_attributed: process
-- CHECK-NEXT: sensitivity all: v(3)
-- CHECK-NEXT: drives
-- CHECK: of_operator: process
-- CHECK-NEXT: sensitivity all: v(4)
-- CHECK-NEXT: drives
-- CHECK: of_operand: process
-- CHECK-NEXT: sensitivity all: v
-- CHECK-NOT: (
-- CHECK-NEXT: drives
-- CHECK: of_open_mark: process
-- CHECK-NEXT: sensitivity all: v
-- CHECK-NOT: (
-- CHECK-NEXT: drives
-- CHECK: of_impure_operator: process
-- CHECK-NEXT: sensitivity all: v
-- CHECK-NOT: (
-- CHECK-NEXT: drives
-- CHECK: of_called: process
-- CHECK-NEXT: sensitivity all: v
-- CHECK-NOT: (
-- CHECK-NEXT: drives
-- CHECK: of_called_operator: process
-- CHECK-NEXT: sensitivity all: v
-- CHECK-NOT: (
-- CHECK-NEXT: drives
-- CHECK: of_not_known: process
-- CHECK-NEXT: sensitivity all: ?
-- CHECK-NEXT: drives
-- CHECK-NOT: error
-- FILE: t.vhd
entity e is
  generic (n : natural := 1);
end entity;
architecture x of e is
  signal v : bit_vector(0 to 7);
  signal converted : bit_vector(0 to 7);
  signal qualified : bit_vector(0 to 7);
  signal enclosed : bit_vector(0 to 7);
  signal attributed : bit_vector(0 to 7);
  signal operator : bit_vector(0 to 7);
  signal operand : bit_vector(0 to 7);
  signal open_mark : bit_vector(0 to 7);
  signal impure_operator : bit_vector(0 to 7);
  signal called : bit_vector(0 to 7);
  signal called_operator : bit_vector(0 to 7);
  signal not_known : bit_vector(0 to 7);
  signal o : bit_vector(0 to 10);
  impure function converted_of return bit is
    constant k : natural := 2;
    subtype ir is natural range 0 to k;
    subtype jr is natural range 0 to k + n;
    function "-" (a, b : integer) return integer is begin return a + b; end function;
    impure function "/" (a, b : integer) return integer is begin return a + b; end function;
    function f (a : integer) return integer is begin return a; end function;
  begin
    return v(ir(2) + n);
  end function;
  impure function qualified_of return bit is
    constant k : natural := 2;
    subtype ir is natural range 0 to k;
    subtype jr is natural range 0 to k + n;
    function "-" (a, b : integer) return integer is begin return a + b; end function;
    impure function "/" (a, b : integer) return integer is begin return a + b; end function;
    function f (a : integer) return integer is begin return a; end function;
  begin
    return v(ir'(k) + n);
  end function;
  impure function enclosed_of return bit is
    constant k : natural := 2;
    subtype ir is natural range 0 to k;
    subtype jr is natural range 0 to k + n;
    function "-" (a, b : integer) return integer is begin return a + b; end function;
    impure function "/" (a, b : integer) return integer is begin return a + b; end function;
    function f (a : integer) return integer is begin return a; end function;
  begin
    return v((k) + n);
  end function;
  impure function attributed_of return bit is
    constant k : natural := 2;
    subtype ir is natural range 0 to k;
    subtype jr is natural range 0 to k + n;
    function "-" (a, b : integer) return integer is begin return a + b; end function;
    impure function "/" (a, b : integer) return integer is begin return a + b; end function;
    function f (a : integer) return integer is begin return a; end function;
  begin
    return v(ir'high + n);
  end function;
  impure function operator_of return bit is
    constant k : natural := 2;
    subtype ir is natural range 0 to k;
    subtype jr is natural range 0 to k + n;
    function "-" (a, b : integer) return integer is begin return a + b; end function;
    impure function "/" (a, b : integer) return integer is begin return a + b; end function;
    function f (a : integer) return integer is begin return a; end function;
  begin
    return v(3 - n);
  end function;
  impure function operand_of return bit is
    constant k : natural := 2;
    subtype ir is natural range 0 to k;
    subtype jr is natural range 0 to k + n;
    function "-" (a, b : integer) return integer is begin return a + b; end function;
    impure function "/" (a, b : integer) return integer is begin return a + b; end function;
    function f (a : integer) return integer is begin return a; end function;
  begin
    return v(k + n);
  end function;
  impure function open_mark_of return bit is
    constant k : natural := 2;
    subtype ir is natural range 0 to k;
    subtype jr is natural range 0 to k + n;
    function "-" (a, b : integer) return integer is begin return a + b; end function;
    impure function "/" (a, b : integer) return integer is begin return a + b; end function;
    function f (a : integer) return integer is begin return a; end function;
  begin
    return v(jr(2) + n);
  end function;
  impure function impure_operator_of return bit is
    constant k : natural := 2;
    subtype ir is natural range 0 to k;
    subtype jr is natural range 0 to k + n;
    function "-" (a, b : integer) return integer is begin return a + b; end function;
    impure function "/" (a, b : integer) return integer is begin return a + b; end function;
    function f (a : integer) return integer is begin return a; end function;
  begin
    return v(3 / n);
  end function;
  impure function called_of return bit is
    constant k : natural := 2;
    subtype ir is natural range 0 to k;
    subtype jr is natural range 0 to k + n;
    function "-" (a, b : integer) return integer is begin return a + b; end function;
    impure function "/" (a, b : integer) return integer is begin return a + b; end function;
    function f (a : integer) return integer is begin return a; end function;
  begin
    return v(f(3));
  end function;
  impure function called_operator_of return bit is
    constant k : natural := 2;
    subtype ir is natural range 0 to k;
    subtype jr is natural range 0 to k + n;
    function "-" (a, b : integer) return integer is begin return a + b; end function;
    impure function "/" (a, b : integer) return integer is begin return a + b; end function;
    function f (a : integer) return integer is begin return a; end function;
  begin
    return v("-"(3, n));
  end function;
  impure function not_known_of return bit is
    constant k : natural := 2;
    subtype ir is natural range 0 to k;
    subtype jr is natural range 0 to k + n;
    function "-" (a, b : integer) return integer is begin return a + b; end function;
    impure function "/" (a, b : integer) return integer is begin return a + b; end function;
    function f (a : integer) return integer is begin return a; end function;
  begin
    return v(ir(n));
  end function;
begin
  p : process
    procedure q is
      constant k : natural := 2;
      subtype ir is natural range 0 to k;
      subtype jr is natural range 0 to k + n;
      function "-" (a, b : integer) return integer is begin return a + b; end function;
      impure function "/" (a, b : integer) return integer is begin return a + b; end function;
      function f (a : integer) return integer is begin return a; end function;
    begin
      converted(ir(2) + n) <= '1';
      qualified(ir'(k) + n) <= '1';
      enclosed((k) + n) <= '1';
      attributed(ir'high + n) <= '1';
      operator(3 - n) <= '1';
      operand(k + n) <= '1';
      open_mark(jr(2) + n) <= '1';
      impure_operator(3 / n) <= '1';
      called(f(3)) <= '1';
      called_operator("-"(3, n)) <= '1';
      not_known(ir(n)) <= '1';
    end procedure;
  begin
    q;
    wait;
  end process;
  converted(0) <= '1';
  of_converted : process (all) begin o(0) <= converted_of; end process;
  of_qualified : process (all) begin o(1) <= qualified_of; end process;
  of_enclosed : process (all) begin o(2) <= enclosed_of; end process;
  of_attributed : process (all) begin o(3) <= attributed_of; end process;
  of_operator : process (all) begin o(4) <= operator_of; end process;
  of_operand : process (all) begin o(5) <= operand_of; end process;
  of_open_mark : process (all) begin o(6) <= open_mark_of; end process;
  of_impure_operator : process (all) begin o(7) <= impure_operator_of; end process;
  of_called : process (all) begin o(8) <= called_of; end process;
  of_called_operator : process (all) begin o(9) <= called_operator_of; end process;
  of_not_known : process (all) begin o(10) <= not_known_of; end process;
end architecture;
