/*
 * smoke.c — test de fumée de l'interface C de formula-engine.
 * Compilation (Linux) :
 *   cc smoke.c -I../include ../../../target/release/libformula_engine_capi.a \
 *      -lm -ldl -lpthread -o formula_smoke && ./formula_smoke
 */
#include <math.h>
#include <stdio.h>
#include <string.h>

#include "formula_engine.h"

static int failures = 0;

#define CHECK(cond, msg)                                                       \
    do {                                                                       \
        if (!(cond)) {                                                         \
            fprintf(stderr, "ECHEC: %s (ligne %d)\n", msg, __LINE__);          \
            failures++;                                                        \
        }                                                                      \
    } while (0)

int main(void) {
    int32_t status = 0;
    FormulaSheet *sheet = formula_sheet_new(NULL, &status);
    CHECK(sheet != NULL && status == FORMULA_OK, "creation de la feuille");
    if (sheet == NULL) {
        return 1;
    }

    CHECK(formula_sheet_set_number(sheet, 1, 1, 3.0) == FORMULA_OK, "A1 = 3");
    CHECK(formula_sheet_set_number(sheet, 2, 1, 12.5) == FORMULA_OK, "B1 = 12.5");
    CHECK(formula_sheet_set_text(sheet, 4, 1, "Pomme") == FORMULA_OK, "D1 = Pomme");

    size_t pos = 0;
    CHECK(formula_sheet_set_formula(sheet, 3, 1, "=ROUND(A1*B1,2)", &pos) == FORMULA_OK,
          "formule C1");
    CHECK(formula_sheet_set_formula(sheet, 3, 2, "=IF(C1>30,C1*5%,0)", &pos) == FORMULA_OK,
          "formule C2");
    CHECK(formula_sheet_set_formula(sheet, 4, 2, "=VLOOKUP(\"Pomme\",D1:D1,1,FALSE)",
                                    &pos) == FORMULA_OK,
          "formule D2 (recherche)");
    CHECK(formula_sheet_recalculate(sheet) == FORMULA_OK, "recalcul");

    double number = 0.0;
    CHECK(formula_sheet_get_number(sheet, 3, 1, &number) == FORMULA_OK, "lecture C1");
    CHECK(fabs(number - 37.5) < 1e-9, "C1 = 37.5");
    CHECK(formula_sheet_get_number(sheet, 3, 2, &number) == FORMULA_OK, "lecture C2");
    CHECK(fabs(number - 1.875) < 1e-9, "C2 = 1.875 (remise 5%)");

    char text[32];
    size_t len = 0;
    CHECK(formula_sheet_get_text(sheet, 4, 2, text, sizeof text, &len) == FORMULA_OK,
          "lecture D2");
    CHECK(strcmp(text, "Pomme") == 0, "D2 = Pomme");

    /* Erreur Excel : division par zero. */
    CHECK(formula_sheet_set_formula(sheet, 5, 1, "=1/0", NULL) == FORMULA_OK,
          "formule E1");
    CHECK(formula_sheet_recalculate(sheet) == FORMULA_OK, "recalcul 2");
    int32_t code = 0;
    CHECK(formula_sheet_get_error(sheet, 5, 1, &code) == FORMULA_OK, "lecture erreur");
    CHECK(code == FORMULA_ERR_DIV0, "E1 = #DIV/0!");

    /* Erreur de syntaxe avec position. */
    pos = 0;
    CHECK(formula_sheet_set_formula(sheet, 6, 1, "=SUM(", &pos) == FORMULA_PARSE_ERROR,
          "formule invalide refusee");
    CHECK(pos == 5, "position de l'erreur = 5");

    /* Reference circulaire. */
    CHECK(formula_sheet_set_formula(sheet, 7, 1, "=H1", NULL) == FORMULA_OK, "G1");
    CHECK(formula_sheet_set_formula(sheet, 8, 1, "=G1", NULL) == FORMULA_OK, "H1");
    CHECK(formula_sheet_recalculate(sheet) == FORMULA_CIRCULAR_REFERENCE,
          "cycle detecte");

    /* Securite : pointeurs nuls. */
    CHECK(formula_sheet_get_number(NULL, 1, 1, &number) == FORMULA_NULL_POINTER,
          "feuille nulle refusee");

    formula_sheet_free(sheet);
    formula_sheet_free(NULL);

    if (failures == 0) {
        printf("formula-engine-capi smoke: OK\n");
        return 0;
    }
    fprintf(stderr, "formula-engine-capi smoke: %d echec(s)\n", failures);
    return 1;
}
