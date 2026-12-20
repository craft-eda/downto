library ieee;
use ieee.std_logic_1164.all;

package mem_model_pkg is
  type mem_model_t is protected
    procedure configure(data_bits : positive);
    procedure write(addr : natural; data : std_ulogic_vector; byte_en : std_ulogic_vector);
    impure function read(addr : natural) return std_ulogic_vector;
    impure function written(addr : natural) return boolean;
    impure function population return natural;
    procedure clear;
  end protected mem_model_t;
end package mem_model_pkg;

package body mem_model_pkg is
  type mem_model_t is protected body
    type word_ptr is access std_ulogic_vector;
    type node_t;
    type node_ptr is access node_t;
    type node_t is record
      addr      : natural;
      data      : word_ptr;
      next_node : node_ptr;
    end record;
    type bucket_array is array (natural range <>) of node_ptr;
    type bucket_ptr is access bucket_array;

    constant BUCKET_COUNT : positive := 61;
    variable buckets : bucket_ptr := null;
    variable width   : positive := 32;
    variable count   : natural := 0;

    impure function find(addr : natural) return node_ptr is
      variable node : node_ptr;
    begin
      if buckets = null then
        return null;
      end if;
      node := buckets(addr mod BUCKET_COUNT);
      while node /= null loop
        if node.addr = addr then
          return node;
        end if;
        node := node.next_node;
      end loop;
      return null;
    end function find;

    procedure configure(data_bits : positive) is
    begin
      assert data_bits mod 8 = 0 report "model width must be whole bytes" severity failure;
      clear;
      width := data_bits;
      if buckets = null then
        buckets := new bucket_array(0 to BUCKET_COUNT - 1);
      end if;
    end procedure configure;

    procedure write(addr : natural; data : std_ulogic_vector; byte_en : std_ulogic_vector) is
      alias d  : std_ulogic_vector(data'length - 1 downto 0) is data;
      alias be : std_ulogic_vector(byte_en'length - 1 downto 0) is byte_en;
      variable node : node_ptr := find(addr);
      variable slot : natural;
    begin
      assert d'length = width and be'length = width / 8
        report "write of " & integer'image(d'length) & " bits to a " &
               integer'image(width) & "-bit model"
        severity failure;
      if node = null then
        slot := addr mod BUCKET_COUNT;
        node := new node_t'(addr => addr,
                            data => new std_ulogic_vector'(d'range => 'U'),
                            next_node => buckets(slot));
        buckets(slot) := node;
        count := count + 1;
      end if;
      for b in be'range loop
        if be(b) = '1' then
          node.data(8 * b + 7 downto 8 * b) := d(8 * b + 7 downto 8 * b);
        end if;
      end loop;
    end procedure write;

    impure function read(addr : natural) return std_ulogic_vector is
      variable node : node_ptr := find(addr);
    begin
      if node = null then
        return (width - 1 downto 0 => 'U');
      end if;
      return node.data.all;
    end function read;

    impure function written(addr : natural) return boolean is
    begin
      return find(addr) /= null;
    end function written;

    impure function population return natural is
    begin
      return count;
    end function population;

    procedure clear is
      variable node, victim : node_ptr;
    begin
      if buckets /= null then
        for i in buckets'range loop
          node := buckets(i);
          while node /= null loop
            victim := node;
            node := node.next_node;
            deallocate(victim.data);
            deallocate(victim);
          end loop;
          buckets(i) := null;
        end loop;
      end if;
      count := 0;
    end procedure clear;
  end protected body mem_model_t;
end package body mem_model_pkg;
