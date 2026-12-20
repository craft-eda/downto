-- Expected-beat queue for stream testbenches: a protected type over a
-- singly linked list, plus a random source with its own seeds.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use ieee.math_real.all;

package axis_scoreboard_pkg is
  constant MAX_DATA_W : positive := 64;
  subtype word_t is std_ulogic_vector(MAX_DATA_W - 1 downto 0);
  subtype keep_t is std_ulogic_vector(MAX_DATA_W / 8 - 1 downto 0);

  type expected_t is record
    data : word_t;
    keep : keep_t;
    last : std_ulogic;
  end record expected_t;

  type scoreboard_t is protected
    procedure push(item : expected_t);
    impure function pop return expected_t;
    impure function size return natural;
    impure function pushed return natural;
    procedure clear;
  end protected scoreboard_t;

  type random_t is protected
    procedure seed(s1, s2 : positive);
    impure function below(n : positive) return natural;
    impure function chance(percent : natural range 0 to 100) return boolean;
    impure function bits(width : positive) return std_ulogic_vector;
  end protected random_t;
end package axis_scoreboard_pkg;

package body axis_scoreboard_pkg is
  type scoreboard_t is protected body
    type node_t;
    type node_ptr is access node_t;
    type node_t is record
      item : expected_t;
      link : node_ptr;
    end record node_t;

    variable head  : node_ptr := null;
    variable tail  : node_ptr := null;
    variable count : natural := 0;
    variable total : natural := 0;

    procedure push(item : expected_t) is
      variable node : node_ptr;
    begin
      node := new node_t'(item => item, link => null);
      if tail = null then
        head := node;
      else
        tail.link := node;
      end if;
      tail  := node;
      count := count + 1;
      total := total + 1;
    end procedure push;

    impure function pop return expected_t is
      variable node   : node_ptr := head;
      variable result : expected_t;
    begin
      assert node /= null report "pop from an empty scoreboard" severity failure;
      result := node.item;
      head   := node.link;
      if head = null then
        tail := null;
      end if;
      deallocate(node);
      count := count - 1;
      return result;
    end function pop;

    impure function size return natural is
    begin
      return count;
    end function size;

    impure function pushed return natural is
    begin
      return total;
    end function pushed;

    procedure clear is
      variable node : node_ptr;
    begin
      while head /= null loop
        node := head;
        head := head.link;
        deallocate(node);
      end loop;
      tail  := null;
      count := 0;
    end procedure clear;
  end protected body scoreboard_t;

  type random_t is protected body
    variable s1_v : positive := 17;
    variable s2_v : positive := 4049;

    procedure seed(s1, s2 : positive) is
    begin
      s1_v := s1;
      s2_v := s2;
    end procedure seed;

    impure function below(n : positive) return natural is
      variable r : real;
    begin
      uniform(s1_v, s2_v, r);
      return integer(trunc(r * real(n)));
    end function below;

    impure function chance(percent : natural range 0 to 100) return boolean is
    begin
      return below(100) < percent;
    end function chance;

    impure function bits(width : positive) return std_ulogic_vector is
      variable result : std_ulogic_vector(width - 1 downto 0);
    begin
      for i in result'range loop
        result(i) := '1' when below(2) = 1 else '0';
      end loop;
      return result;
    end function bits;
  end protected body random_t;
end package body axis_scoreboard_pkg;
