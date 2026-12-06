#include <stdio.h>
#include <stdbool.h>
#include "uthash.h"

struct res {
	long int id;
	int seq;
	UT_hash_handle hh;
};

const int max_depth = 20;
char *rec_markers;

const char* opnames[] = {
  "[0->3]",
  "[/2]",
  "[9]",
  "[bksp]",
  "[oct]",
  "[*5]",
  "[1->9]",
  "[4]",
  "[*7]",
  "[*9]"
};

// [0->3] [/2] [9] [bksp] [oct] [*5] [1->9] [4] [*7] [*9]
long int op(int opcode, long int input) {
	long int res;
	long int m = 1;
	switch (opcode) {
		case 0: // [0->3]
			res = 0;
			if (input == 0) {
				return 3;
			};
			while (input > 0) {
				long int dig = input % 10;
				if (dig == 0) {
					dig = 3;
				};
				res += m*dig;
				m *= 10;
				input /=10;
			};
			return res;
		case 1: // [/2]
			return input/2;
		case 2: // [9]
			return input*10+9;
		case 3: // [bksp]
			return input/10;
		case 4: // [oct]
			res = 0;
			while (input > 0) {
				long int dig = input % 8;
				res += m*dig;
				m *= 10;
				input /= 8;
			};
			return res;
		case 5: // [*5]
			return input * 5;
		case 6: // [1->9]
			res = 0;
			long int m = 1;
			while (input > 0) {
				long int dig = input % 10;
				if (dig == 1) {
					dig = 9;
				};
				res += m*dig;
				m *= 10;
				input /=10;
			};
			return res;
		case 7: // [4]
			return input*10 + 4;
		case 8: // [*7]
			return input * 7;
		case 9: // [*9]
			return input * 9;
	};
};

long int op2(int opcode, long int input) {
	long int res = op(opcode, input);
	if (res >= 10000) {
		return input;
	};
	return res;
};
struct res *known = NULL;	
struct res *known2 = NULL;	

void add_value(long int v, int seq) {
	struct res *s;
	HASH_FIND_INT(known, &v, s);
	if (s==NULL) {
		s = (struct res *)malloc(sizeof *s);
		s->id = v;
		HASH_ADD_INT(known, id, s);
		s->seq = seq;
	};
};

void add_value2(long int v, int seq) {
	struct res *s;
	HASH_FIND_INT(known2, &v, s);
	if (s==NULL) {
		s = (struct res *)malloc(sizeof *s);
		s->id = v;
		HASH_ADD_INT(known2, id, s);
		s->seq = seq;
	};
};


void print_res(struct res *r) {
	printf("%ld: ", r->id);
	int seq = r->seq;
	while (seq > 0) {
		int dig = seq % 100;
		printf("%s", opnames[dig]);
		seq = seq / 100;
	};
	printf("\n");
};


void recursive_part_2(long int input, int depth);

void rec_mark(long int input, int depth) {
    rec_markers[input * max_depth + depth] = 1;
}

bool check_rec_mark(long int input, int depth) {
    return rec_markers[input * max_depth + depth] == 1;
};
	

void recursive_part_2(long int input, int depth) {
	if (check_rec_mark(input, depth)) {
		return;
	};
	rec_mark(input, depth);	
	if (depth < 0) {
		add_value2(input, 0);
		return;
	};
	for(int i=0; i<9; i++) {
		long int v = op2(i, input);
		recursive_part_2(v, depth - 1);
	};
};





void main() {

	for(int i=0; i<9; i++) {
		add_value(op(i,0), i);
		add_value2(op2(i,0), i);

		for(int j=0;j<9;j++) {
			add_value(op(i,op(j,0)), i + j * 100);
			add_value2(op2(i,op2(j,0)), i + j * 100);
	       		for(int k=0;k<9;k++) {
				add_value(op(i,op(j,op(k,0))), i + j * 100 + k * 10000);
				add_value2(op2(i,op2(j,op2(k,0))), i + j * 100 + k * 10000);
	       			for(int l=0;l<9;l++) {
					add_value2( 
						op2(i,
						op2(j,
						op2(k,
						op2(l,0)))), i + j * 100 + k * 10000 + l*1000000);
				}
			}
		}
	}
	long int sum = 0;
	for (struct res *r=known; r!= NULL; r=r->hh.next) {
		print_res(r);
		sum += r->id;
	};	
	printf("%ld\n",sum);
	rec_markers = malloc(10000 * max_depth);
	for (int i = 0; i<10000 * max_depth; i++) {
		rec_markers[i] = 0;
	};
	printf("Part2:");
	for(int depth = 3; depth<max_depth; depth ++) {
	recursive_part_2(0, depth);
	sum =0 ;
	for (struct res *r=known2; r!= NULL; r=r->hh.next) {
//		print_res(r);
		sum += r->id;
	};	
	printf("%d %ld\n",depth,sum);
	}
};
