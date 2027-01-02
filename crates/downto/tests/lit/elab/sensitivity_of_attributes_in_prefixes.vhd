-- In an index expression that the rule of LRM 10.2 leaves out, the prefix of an
-- attribute adds a signal only if the attribute reads it: an event, a last value
-- or an implicit signal (16.2.4). The attributes of a type, an array or a name
-- (16.2.2, 16.2.3, 16.2.5) and those of a specification (7.2) do not read it
-- (decision 0073).
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: whole: assignment
-- CHECK-NEXT: sensitivity m(3)
-- CHECK-NOT: also
-- CHECK: other: assignment
-- CHECK-NEXT: sensitivity m(3)
-- CHECK-NOT: also
-- CHECK: subtypes: assignment
-- CHECK-NEXT: sensitivity m(0)
-- CHECK-NOT: also
-- CHECK: a_left: assignment
-- CHECK-NEXT: sensitivity m; also i
-- CHECK-NOT: ,
-- CHECK: a_right: assignment
-- CHECK-NEXT: sensitivity m; also i
-- CHECK-NOT: ,
-- CHECK: a_high: assignment
-- CHECK-NEXT: sensitivity m; also i
-- CHECK-NOT: ,
-- CHECK: a_low: assignment
-- CHECK-NEXT: sensitivity m; also i
-- CHECK-NOT: ,
-- CHECK: a_length: assignment
-- CHECK-NEXT: sensitivity m; also i
-- CHECK-NOT: ,
-- CHECK: a_ascending: assignment
-- CHECK-NEXT: sensitivity m; also i
-- CHECK-NOT: ,
-- CHECK: a_range: assignment
-- CHECK-NEXT: sensitivity row, v; also i
-- CHECK-NOT: ,
-- CHECK: a_reverse: assignment
-- CHECK-NEXT: sensitivity up, v; also i
-- CHECK-NOT: ,
-- CHECK: a_element: assignment
-- CHECK-NEXT: sensitivity m; also i
-- CHECK-NOT: ,
-- CHECK: a_named: assignment
-- CHECK-NEXT: sensitivity m; also i
-- CHECK-NOT: ,
-- CHECK: a_specified: assignment
-- CHECK-NEXT: sensitivity m; also i
-- CHECK-NOT: ,
-- CHECK: a_part: assignment
-- CHECK-NEXT: sensitivity m; also i
-- CHECK-NOT: ,
-- CHECK: a_slice: assignment
-- CHECK-NEXT: sensitivity m; also i
-- CHECK-NOT: ,
-- CHECK: a_call: assignment
-- CHECK-NEXT: sensitivity m; also i
-- CHECK-NOT: ,
-- CHECK: t_value: assignment
-- CHECK-NEXT: sensitivity m; also s
-- CHECK-NOT: ,
-- CHECK: t_image: assignment
-- CHECK-NEXT: sensitivity m; also i, s
-- CHECK-NOT: ,
-- CHECK: s_event: assignment
-- CHECK-NEXT: sensitivity m; also i, v
-- CHECK-NOT: ,
-- CHECK: s_active: assignment
-- CHECK-NEXT: sensitivity m; also i, v
-- CHECK-NOT: ,
-- CHECK: s_last_event: assignment
-- CHECK-NEXT: sensitivity m; also v
-- CHECK-NOT: ,
-- CHECK: s_last_active: assignment
-- CHECK-NEXT: sensitivity m; also v
-- CHECK-NOT: ,
-- CHECK: s_last_value: assignment
-- CHECK-NEXT: sensitivity m; also s
-- CHECK-NOT: ,
-- CHECK: s_stable: assignment
-- CHECK-NEXT: sensitivity m; also v'stable
-- CHECK-NOT: ,
-- CHECK: s_delayed: assignment
-- CHECK-NEXT: sensitivity m; also s'delayed
-- CHECK-NOT: ,
-- CHECK: prefix: assertion
-- CHECK-NEXT: sensitivity row, m
-- CHECK-NOT: also
-- FILE: t.vhd
entity top is
  port (i : in integer range 0 to 3; v : in bit_vector(3 downto 0); q : out bit_vector(0 to 31));
end entity;
architecture rtl of top is
  type rec is record f : bit; end record;
  type recs is array (integer range <>) of rec;
  type rows is array (0 to 3) of bit_vector(3 downto 0);
  attribute place : integer;
  attribute place of v : signal is 2;
  signal m : recs(0 to 3);
  type ups is array (0 to 3) of bit_vector(0 to 3);
  signal row : rows;
  signal up : ups;
  signal s : bit;
  function size(n : natural) return bit_vector is
    variable w : bit_vector(1 to n);
  begin
    return w;
  end function;
  function pass(n : integer) return integer is begin return n; end function;
begin
  -- The index is static, and the whole name with it.
  whole : q(0) <= m(m'high).f;
  other : q(1) <= m(v'length - 1).f;
  subtypes : q(2) <= m(v'subtype'low).f;
  -- It moves with i alone.
  a_left : q(3) <= m(i + v'left - 3).f;
  a_right : q(4) <= m(i + v'right(1)).f;
  a_high : q(5) <= m(i + v'high - 3).f;
  a_low : q(6) <= m(i + v'low).f;
  a_length : q(7) <= m(i + v'length - 4).f;
  a_ascending : q(8) <= m(i + boolean'pos(v'ascending)).f;
  a_range : q(9 to 12) <= row(i)(v'range);
  a_reverse : q(13 to 16) <= up(i)(v'reverse_range);
  a_element : q(17) <= m(i + row'element'low).f;
  a_named : q(18) <= m(i + v'simple_name'length - 1).f;
  a_specified : q(19) <= m(i + v'place - 2).f;
  -- The prefix is a part of a signal or a call. Its indexes are left out too.
  a_part : q(20) <= m(i + row(pass(i) mod 4)'length - 4).f;
  a_slice : q(21) <= m(i + v(i downto 0)'length - 1).f;
  a_call : q(22) <= m(i + size(bit'pos(s))'length).f;
  -- The value of a function of a type is that of its actual.
  t_value : q(23) <= m(bit'pos(s)).f;
  t_image : q(24) <= m(i + integer'value(bit'image(s))).f;
  -- These read the signal.
  s_event : q(25) <= m(i + boolean'pos(v'event)).f;
  s_active : q(26) <= m(i + boolean'pos(v'active)).f;
  s_last_event : q(27) <= m(boolean'pos(v'last_event > 1 ns)).f;
  s_last_active : q(28) <= m(boolean'pos(v'last_active > 1 ns)).f;
  s_last_value : q(29) <= m(bit'pos(s'last_value)).f;
  s_stable : q(30) <= m(boolean'pos(v'stable(1 ns))).f;
  s_delayed : q(31) <= m(bit'pos(s'delayed(1 ns))).f;
  -- The text has the indexes of this name, whose value is not read either.
  prefix : assert row(bit'pos(m(i).f))'length = 4;
end architecture;
