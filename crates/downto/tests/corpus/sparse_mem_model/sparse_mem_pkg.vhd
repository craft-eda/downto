-- Sparse byte-addressed memory model: pages are allocated on first write,
-- kept in hashed singly linked lists and freed with deallocate.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package sparse_mem_pkg is
  subtype byte_t is std_ulogic_vector(7 downto 0);
  subtype word_t is std_ulogic_vector(31 downto 0);

  type sparse_mem_t is protected
    procedure set_page_bits(bits : positive);
    procedure write_byte(addr : natural; data : byte_t);
    impure function read_byte(addr : natural) return byte_t;
    procedure write_word(addr : natural; data : word_t; enables : std_ulogic_vector(3 downto 0));
    impure function read_word(addr : natural) return word_t;
    procedure free_page(addr : natural);
    procedure clear;
    impure function pages return natural;
    impure function allocations return natural;
    impure function is_mapped(addr : natural) return boolean;
  end protected sparse_mem_t;
end package sparse_mem_pkg;

package body sparse_mem_pkg is
  type sparse_mem_t is protected body
    type byte_array is array (natural range <>) of byte_t;
    type page_ptr is access byte_array;
    type node_t;
    type node_ptr is access node_t;
    type node_t is record
      page_no   : natural;
      data      : page_ptr;
      next_node : node_ptr;
    end record node_t;
    constant BUCKETS : positive := 16;
    type bucket_array is array (0 to BUCKETS - 1) of node_ptr;

    variable table     : bucket_array := (others => null);
    variable page_bits : positive := 8;
    variable live      : natural := 0;
    variable allocated : natural := 0;

    impure function page_size return positive is
    begin
      return 2 ** page_bits;
    end function page_size;

    impure function find(page_no : natural) return node_ptr is
      variable n : node_ptr := table(page_no mod BUCKETS);
    begin
      while n /= null loop
        if n.page_no = page_no then
          return n;
        end if;
        n := n.next_node;
      end loop;
      return null;
    end function find;

    procedure set_page_bits(bits : positive) is
    begin
      assert live = 0 report "page size changed while pages are mapped" severity failure;
      page_bits := bits;
    end procedure set_page_bits;

    procedure write_byte(addr : natural; data : byte_t) is
      constant page_no : natural := addr / page_size;
      variable n       : node_ptr := find(page_no);
    begin
      if n = null then
        n := new node_t'(page_no   => page_no,
                         data      => new byte_array'(0 to page_size - 1 => (others => 'U')),
                         next_node => table(page_no mod BUCKETS));
        table(page_no mod BUCKETS) := n;
        live      := live + 1;
        allocated := allocated + 1;
      end if;
      n.data(addr mod page_size) := data;
    end procedure write_byte;

    impure function read_byte(addr : natural) return byte_t is
      variable n : node_ptr := find(addr / page_size);
    begin
      if n = null then
        return (others => 'U');
      end if;
      return n.data.all(addr mod page_size);
    end function read_byte;

    procedure write_word(addr : natural; data : word_t; enables : std_ulogic_vector(3 downto 0)) is
    begin
      for b in 0 to 3 loop
        if enables(b) = '1' then
          write_byte(addr + b, data(8 * b + 7 downto 8 * b));
        end if;
      end loop;
    end procedure write_word;

    impure function read_word(addr : natural) return word_t is
      variable w : word_t;
    begin
      for b in 0 to 3 loop
        w(8 * b + 7 downto 8 * b) := read_byte(addr + b);
      end loop;
      return w;
    end function read_word;

    procedure free_page(addr : natural) is
      constant page_no : natural := addr / page_size;
      variable prev    : node_ptr := null;
      variable n       : node_ptr := table(page_no mod BUCKETS);
    begin
      while n /= null loop
        if n.page_no = page_no then
          if prev = null then
            table(page_no mod BUCKETS) := n.next_node;
          else
            prev.next_node := n.next_node;
          end if;
          deallocate(n.data);
          deallocate(n);
          live := live - 1;
          return;
        end if;
        prev := n;
        n    := n.next_node;
      end loop;
    end procedure free_page;

    procedure clear is
      variable n, following : node_ptr;
    begin
      for b in table'range loop
        n := table(b);
        while n /= null loop
          following := n.next_node;
          deallocate(n.data);
          deallocate(n);
          n := following;
        end loop;
        table(b) := null;
      end loop;
      live := 0;
    end procedure clear;

    impure function pages return natural is
    begin
      return live;
    end function pages;

    impure function allocations return natural is
    begin
      return allocated;
    end function allocations;

    impure function is_mapped(addr : natural) return boolean is
    begin
      return find(addr / page_size) /= null;
    end function is_mapped;
  end protected body sparse_mem_t;
end package body sparse_mem_pkg;
