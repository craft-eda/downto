-- A sorted singly linked list of (key, id) pairs on the heap: the reference
-- model of the insertion sorter.
use std.textio.all;

package list_pkg is
  type node_t;
  type node_ptr is access node_t;
  type node_t is record
    key       : natural;
    id        : natural;
    next_node : node_ptr;
  end record node_t;

  -- Inserts after every node with a key not greater than `key`, so equal
  -- keys keep their insertion order.
  procedure insert_sorted (variable list : inout node_ptr; key, id : in natural);
  procedure pop_front (
    variable list : inout node_ptr;
    variable key  : out natural;
    variable id   : out natural);
  -- Functions cannot take access values, so the queries are procedures.
  procedure length_of (variable list : in node_ptr; variable n : out natural);
  procedure check_sorted (variable list : in node_ptr; variable ok : out boolean);
  procedure free_all (variable list : inout node_ptr);
  procedure append_image (
    variable list : in node_ptr;
    variable text : inout line;
    limit         : in positive := 12);
end package list_pkg;

package body list_pkg is
  procedure insert_sorted (variable list : inout node_ptr; key, id : in natural) is
    variable fresh  : node_ptr := new node_t'(key, id, null);
    variable cursor : node_ptr;
  begin
    if list = null or key < list.key then
      fresh.next_node := list;
      list            := fresh;
      return;
    end if;
    cursor := list;
    while cursor.next_node /= null and cursor.next_node.key <= key loop
      cursor := cursor.next_node;
    end loop;
    fresh.next_node  := cursor.next_node;
    cursor.next_node := fresh;
  end procedure insert_sorted;

  procedure pop_front (
    variable list : inout node_ptr;
    variable key  : out natural;
    variable id   : out natural) is
    variable old : node_ptr := list;
  begin
    assert old /= null report "list_pkg: pop from an empty list" severity failure;
    key  := old.key;
    id   := old.id;
    list := old.next_node;
    deallocate(old);
  end procedure pop_front;

  procedure length_of (variable list : in node_ptr; variable n : out natural) is
    variable count  : natural  := 0;
    variable cursor : node_ptr := list;
  begin
    while cursor /= null loop
      count  := count + 1;
      cursor := cursor.next_node;
    end loop;
    n := count;
  end procedure length_of;

  procedure check_sorted (variable list : in node_ptr; variable ok : out boolean) is
    variable cursor : node_ptr := list;
  begin
    ok := true;
    while cursor /= null and cursor.next_node /= null loop
      if cursor.next_node.key < cursor.key then
        ok := false;
        return;
      end if;
      cursor := cursor.next_node;
    end loop;
  end procedure check_sorted;

  procedure free_all (variable list : inout node_ptr) is
    variable doomed : node_ptr;
  begin
    while list /= null loop
      doomed := list;
      list   := list.next_node;
      deallocate(doomed);
    end loop;
  end procedure free_all;

  procedure append_image (
    variable list : in node_ptr;
    variable text : inout line;
    limit         : in positive := 12) is
    variable cursor : node_ptr := list;
    variable shown  : natural  := 0;
  begin
    while cursor /= null loop
      if shown = limit then
        write(text, string'("..."));
        return;
      end if;
      write(text, cursor.key);
      write(text, ':');
      write(text, cursor.id);
      write(text, ' ');
      shown  := shown + 1;
      cursor := cursor.next_node;
    end loop;
  end procedure append_image;
end package body list_pkg;
