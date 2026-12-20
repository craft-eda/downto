-- An in-order scoreboard and a latency statistics collector, both protected
-- types. The scoreboard stores expectations in a ring held in a heap array
-- that grows on demand.
library ieee;
use ieee.std_logic_1164.all;

package scoreboard_pkg is
  type expectation_t is record
    tag      : natural;
    data     : std_ulogic_vector(31 downto 0);
    issue_at : time;
  end record expectation_t;

  type scoreboard_t is protected
    procedure set_name (name : string);
    procedure expect (tag : natural; data : std_ulogic_vector(31 downto 0));
    procedure check (tag : natural; data : std_ulogic_vector(31 downto 0));
    impure function pending return natural;
    impure function matched return natural;
    impure function mismatched return natural;
    impure function oldest_issue return time;
    procedure final_report;
  end protected scoreboard_t;

  type stats_t is protected
    procedure sample (value : time);
    impure function count return natural;
    impure function minimum return time;
    impure function maximum return time;
    impure function mean return time;
  end protected stats_t;
end package scoreboard_pkg;

package body scoreboard_pkg is

  type scoreboard_t is protected body
    type ring_t is array (natural range <>) of expectation_t;
    type ring_ptr is access ring_t;
    type name_ptr is access string;

    variable ring     : ring_ptr := new ring_t(0 to 3);
    variable first    : natural  := 0;
    variable used     : natural  := 0;
    variable good     : natural  := 0;
    variable bad      : natural  := 0;
    variable label_of : name_ptr := new string'("scoreboard");

    procedure set_name (name : string) is
    begin
      deallocate(label_of);
      label_of := new string'(name);
    end procedure set_name;

    procedure grow is
      variable bigger : ring_ptr := new ring_t(0 to 2 * ring'length - 1);
    begin
      for i in 0 to used - 1 loop
        bigger(i) := ring((first + i) mod ring'length);
      end loop;
      deallocate(ring);
      ring  := bigger;
      first := 0;
    end procedure grow;

    procedure expect (tag : natural; data : std_ulogic_vector(31 downto 0)) is
    begin
      if used = ring'length then
        grow;
      end if;
      ring((first + used) mod ring'length) := (tag => tag, data => data, issue_at => now);
      used := used + 1;
    end procedure expect;

    procedure check (tag : natural; data : std_ulogic_vector(31 downto 0)) is
      variable want : expectation_t;
    begin
      assert used > 0
        report label_of.all & ": unexpected tag " & integer'image(tag) severity failure;
      want  := ring(first);
      first := (first + 1) mod ring'length;
      used  := used - 1;
      if want.tag = tag and want.data = data then
        good := good + 1;
      else
        bad := bad + 1;
        report label_of.all & ": got tag " & integer'image(tag) & " data " & to_hstring(data)
          & ", expected tag " & integer'image(want.tag) & " data " & to_hstring(want.data)
          severity failure;
      end if;
    end procedure check;

    impure function pending return natural is
    begin
      return used;
    end function pending;

    impure function matched return natural is
    begin
      return good;
    end function matched;

    impure function mismatched return natural is
    begin
      return bad;
    end function mismatched;

    impure function oldest_issue return time is
    begin
      if used = 0 then
        return now;
      end if;
      return ring(first).issue_at;
    end function oldest_issue;

    procedure final_report is
    begin
      report label_of.all & ": " & integer'image(good) & " matched, "
        & integer'image(bad) & " mismatched, " & integer'image(used) & " pending, ring of "
        & integer'image(ring'length);
    end procedure final_report;
  end protected body scoreboard_t;

  type stats_t is protected body
    variable n     : natural := 0;
    variable total : time    := 0 ns;
    variable lo    : time    := time'high;
    variable hi    : time    := 0 ns;

    procedure sample (value : time) is
    begin
      n     := n + 1;
      total := total + value;
      if value < lo then
        lo := value;
      end if;
      if value > hi then
        hi := value;
      end if;
    end procedure sample;

    impure function count return natural is
    begin
      return n;
    end function count;

    impure function minimum return time is
    begin
      return lo;
    end function minimum;

    impure function maximum return time is
    begin
      return hi;
    end function maximum;

    impure function mean return time is
    begin
      if n = 0 then
        return 0 ns;
      end if;
      return total / n;
    end function mean;
  end protected body stats_t;

end package body scoreboard_pkg;
