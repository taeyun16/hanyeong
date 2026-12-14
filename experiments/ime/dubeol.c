#include "dubeol.h"
#include <stddef.h>

static const uint16_t leads[] = u"ㄱㄲㄴㄷㄸㄹㅁㅂㅃㅅㅆㅇㅈㅉㅊㅋㅌㅍㅎ";
static const uint16_t tails[] = u"ㄱㄲㄳㄴㄵㄶㄷㄹㄺㄻㄼㄽㄾㄿㅀㅁㅂㅄㅅㅆㅇㅈㅊㅋㅌㅍㅎ";

static int position(const uint16_t *keys, uint16_t ch) {
    for (int i = 0; keys[i]; i++) if (keys[i] == ch) return i;
    return -1;
}

static uint16_t jamo(char key) {
    static const uint16_t normal[] = u"ㅁㅠㅊㅇㄷㄹㅎㅗㅑㅓㅏㅣㅡㅜㅐㅔㅂㄱㄴㅅㅕㅍㅈㅌㅛㅋ";
    static const uint16_t shift[]  = u"ㅁㅠㅊㅇㄸㄹㅎㅗㅑㅓㅏㅣㅡㅜㅒㅖㅃㄲㄴㅆㅕㅍㅉㅌㅛㅋ";
    if (key >= 'a' && key <= 'z') return normal[key-'a'];
    if (key >= 'A' && key <= 'Z') return shift[key-'A'];
    return 0;
}

typedef struct { uint16_t left, right, combined; } Pair;
static const Pair pairs[] = {
    {u'ㅗ',u'ㅏ',u'ㅘ'}, {u'ㅗ',u'ㅐ',u'ㅙ'}, {u'ㅗ',u'ㅣ',u'ㅚ'},
    {u'ㅜ',u'ㅓ',u'ㅝ'}, {u'ㅜ',u'ㅔ',u'ㅞ'}, {u'ㅜ',u'ㅣ',u'ㅟ'}, {u'ㅡ',u'ㅣ',u'ㅢ'},
    {u'ㄱ',u'ㅅ',u'ㄳ'}, {u'ㄴ',u'ㅈ',u'ㄵ'}, {u'ㄴ',u'ㅎ',u'ㄶ'},
    {u'ㄹ',u'ㄱ',u'ㄺ'}, {u'ㄹ',u'ㅁ',u'ㄻ'}, {u'ㄹ',u'ㅂ',u'ㄼ'},
    {u'ㄹ',u'ㅅ',u'ㄽ'}, {u'ㄹ',u'ㅌ',u'ㄾ'}, {u'ㄹ',u'ㅍ',u'ㄿ'},
    {u'ㄹ',u'ㅎ',u'ㅀ'}, {u'ㅂ',u'ㅅ',u'ㅄ'}
};

static uint16_t join(uint16_t a, uint16_t b) {
    for (size_t i=0; i<sizeof pairs/sizeof *pairs; i++)
        if (pairs[i].left == a && pairs[i].right == b) return pairs[i].combined;
    return 0;
}

// Remove the final keystroke, returning the part that moved off the syllable.
static uint16_t pop(uint16_t *part) {
    for (size_t i=0; i<sizeof pairs/sizeof *pairs; i++) {
        if (pairs[i].combined == *part) {
            *part = pairs[i].left;
            return pairs[i].right;
        }
    }
    uint16_t old = *part;
    *part = 0;
    return old;
}

uint16_t dubeol_mark(const Dubeol *s) {
    if (!s->lead) return s->vowel;
    if (!s->vowel) return s->lead;
    // Unicode Hangul syllable composition, 19 leading × 21 medial × 28 final.
    int l = position(leads,s->lead), v = s->vowel-u'ㅏ';
    int t = s->tail ? position(tails,s->tail)+1 : 0;
    return (uint16_t)(0xac00 + (l*21+v)*28 + t);
}

uint16_t dubeol_feed(Dubeol *s, char key) {
    uint16_t j = jamo(key);
    if (!j) return 0;
    if (j >= u'ㅏ') {
        if (!s->vowel) {
            s->vowel = j;
            return 0;
        }
        if (s->tail) {
            // 값 + ㅏ → 갑 + 사. Keep only the new block marked.
            uint16_t next = pop(&s->tail);
            uint16_t commit = dubeol_mark(s);
            *s = (Dubeol){.lead=next,.vowel=j};
            return commit;
        }
        uint16_t compound = join(s->vowel,j);
        if (compound) {
            s->vowel = compound;
            return 0;
        }
    } else if (s->lead && s->vowel) {
        uint16_t tail = s->tail ? join(s->tail,j) : (position(tails,j)>=0 ? j : 0);
        if (tail) {
            s->tail = tail;
            return 0;
        }
    }
    uint16_t commit = dubeol_mark(s);
    *s = j >= u'ㅏ' ? (Dubeol){.vowel=j} : (Dubeol){.lead=j};
    return commit;
}

bool dubeol_erase(Dubeol *s) {
    if (s->tail) pop(&s->tail);
    else if (s->vowel) pop(&s->vowel);
    else if (s->lead) s->lead = 0;
    else return false;
    return true;
}
