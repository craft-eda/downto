-- A generic, unbounded or bounded FIFO queue for testbench models.
--
-- The queue is a protected type holding a singly linked list of nodes
-- allocated on the heap. The element type, its image function and an
-- optional capacity are generics of the package; every instance of the
-- package declares its own queue type.
library std;
use std.textio.all;

package queue_gpkg is
  generic (
    type element_t;
    function image (e : element_t) return string;
    CAPACITY : natural := 0  -- 0 means unbounded
  );

  type queue_t is protected
    procedure push (e : in element_t);
    impure function pop return element_t;
    impure function peek return element_t;
    impure function size return natural;
    impure function is_empty return boolean;
    impure function is_full return boolean;
    impure function high_water return natural;
    procedure clear;
    impure function dump return string;
  end protected queue_t;

  -- How many elements a dump shows before it elides the rest.
  constant DUMP_LIMIT : positive := 16;
end package queue_gpkg;

package body queue_gpkg is

  type queue_t is protected body
    type node_t;
    type node_ptr is access node_t;
    type node_t is record
      value     : element_t;
      next_node : node_ptr;
    end record node_t;

    variable head  : node_ptr := null;
    variable tail  : node_ptr := null;
    variable count : natural  := 0;
    variable peak  : natural  := 0;

    procedure push (e : in element_t) is
      variable node : node_ptr;
    begin
      assert CAPACITY = 0 or count < CAPACITY
        report "queue_gpkg: push on a full queue of capacity " & integer'image(CAPACITY)
        severity failure;
      node := new node_t'(value => e, next_node => null);
      if tail = null then
        head := node;
      else
        tail.next_node := node;
      end if;
      tail  := node;
      count := count + 1;
      if count > peak then
        peak := count;
      end if;
    end procedure push;

    impure function pop return element_t is
      variable node   : node_ptr := head;
      variable result : element_t;
    begin
      assert node /= null report "queue_gpkg: pop on an empty queue" severity failure;
      result := node.value;
      head   := node.next_node;
      if head = null then
        tail := null;
      end if;
      deallocate(node);
      count := count - 1;
      return result;
    end function pop;

    impure function peek return element_t is
    begin
      assert head /= null report "queue_gpkg: peek on an empty queue" severity failure;
      return head.value;
    end function peek;

    impure function size return natural is
    begin
      return count;
    end function size;

    impure function is_empty return boolean is
    begin
      return count = 0;
    end function is_empty;

    impure function is_full return boolean is
    begin
      return CAPACITY /= 0 and count >= CAPACITY;
    end function is_full;

    impure function high_water return natural is
    begin
      return peak;
    end function high_water;

    procedure clear is
      variable node : node_ptr;
    begin
      while head /= null loop
        node := head;
        head := head.next_node;
        deallocate(node);
      end loop;
      tail  := null;
      count := 0;
    end procedure clear;

    impure function dump return string is
      variable text  : line;
      variable node  : node_ptr := head;
      variable shown : natural  := 0;
    begin
      write(text, string'("["));
      while node /= null and shown < DUMP_LIMIT loop
        if shown > 0 then
          write(text, string'(", "));
        end if;
        write(text, image(node.value));
        shown := shown + 1;
        node  := node.next_node;
      end loop;
      if node /= null then
        write(text, string'(", ..."));
      end if;
      write(text, string'("]"));
      return text.all;
    end function dump;
  end protected body queue_t;

end package body queue_gpkg;
