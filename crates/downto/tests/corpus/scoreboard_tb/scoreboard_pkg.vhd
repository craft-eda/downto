library ieee;
use ieee.std_logic_1164.all;

package scoreboard_pkg is
  subtype sample_t is std_ulogic_vector(15 downto 0);

  type scoreboard_t is protected
    procedure expect(value : sample_t; tag : string := "");
    procedure check(actual : sample_t);
    impure function pending return natural;
    impure function errors return natural;
    impure function matches return natural;
    procedure flush;
  end protected scoreboard_t;
end package scoreboard_pkg;

package body scoreboard_pkg is
  type scoreboard_t is protected body
    type entry_t;
    type entry_ptr is access entry_t;
    type tag_ptr is access string;
    type entry_t is record
      value : sample_t;
      tag   : tag_ptr;
      next_entry : entry_ptr;
    end record;

    variable head, tail : entry_ptr := null;
    variable count      : natural := 0;
    variable mismatches : natural := 0;
    variable hits       : natural := 0;

    procedure expect(value : sample_t; tag : string := "") is
      variable node : entry_ptr;
    begin
      node := new entry_t'(value => value, tag => new string'(tag), next_entry => null);
      if tail = null then
        head := node;
      else
        tail.next_entry := node;
      end if;
      tail  := node;
      count := count + 1;
    end procedure;

    procedure pop(value : out sample_t; tag : out tag_ptr) is
      variable old : entry_ptr := head;
    begin
      value := old.value;
      tag   := old.tag;
      head  := old.next_entry;
      if head = null then
        tail := null;
      end if;
      deallocate(old);
      count := count - 1;
    end procedure;

    procedure check(actual : sample_t) is
      variable expected : sample_t;
      variable tag      : tag_ptr;
    begin
      if head = null then
        report "unexpected sample " & to_hstring(actual) severity error;
        mismatches := mismatches + 1;
        return;
      end if;
      pop(expected, tag);
      if actual ?= expected then
        hits := hits + 1;
      else
        report "sample " & tag.all & ": got " & to_hstring(actual)
          & " expected " & to_hstring(expected) severity error;
        mismatches := mismatches + 1;
      end if;
      deallocate(tag);
    end procedure;

    impure function pending return natural is
    begin
      return count;
    end function;

    impure function errors return natural is
    begin
      return mismatches;
    end function;

    impure function matches return natural is
    begin
      return hits;
    end function;

    procedure flush is
      variable discard : sample_t;
      variable tag     : tag_ptr;
    begin
      while head /= null loop
        pop(discard, tag);
        deallocate(tag);
      end loop;
    end procedure;
  end protected body scoreboard_t;
end package body scoreboard_pkg;
