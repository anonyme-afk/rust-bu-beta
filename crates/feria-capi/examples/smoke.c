/*
 * smoke.c — test de fumée de l'interface C de feria.
 * Compilation (Linux) :
 *   cc smoke.c -I../include ../../../target/release/libferia_capi.a \
 *      -lm -ldl -lpthread -o feria_smoke && ./feria_smoke
 */
#include <stdio.h>
#include <string.h>

#include "feria.h"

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
    FeriaCalendar *fr = feria_calendar_new(FERIA_COUNTRY_FRANCE, &status);
    CHECK(fr != NULL && status == FERIA_OK, "creation du calendrier France");
    if (fr == NULL) {
        return 1;
    }

    int32_t is_holiday = 0;
    CHECK(feria_is_holiday(fr, 2024, 7, 14, &is_holiday) == FERIA_OK && is_holiday == 1,
          "14 juillet 2024 ferie");

    int32_t is_business = 0;
    CHECK(feria_is_business_day(fr, 2024, 7, 14, &is_business) == FERIA_OK &&
              is_business == 0,
          "14 juillet 2024 non ouvre");

    int32_t y = 0;
    uint8_t m = 0, d = 0;
    CHECK(feria_next_business_day(fr, 2024, 5, 8, &y, &m, &d) == FERIA_OK, "appel suivant");
    CHECK(y == 2024 && m == 5 && d == 10, "jour ouvre suivant le 8 mai 2024 = 10 mai");

    CHECK(feria_add_business_days(fr, 2024, 7, 1, 10, &y, &m, &d) == FERIA_OK, "ajout 10 j");
    CHECK(y == 2024 && m == 7 && d == 15, "1er juillet + 10 jours ouvres = 15 juillet");

    int64_t days = 0;
    CHECK(feria_business_days_between(fr, 2024, 7, 1, 2024, 7, 15, &days) == FERIA_OK,
          "comptage jours ouvres");
    CHECK(days == 10, "10 jours ouvres entre le 1er et le 15 juillet 2024");

    int32_t count = 0;
    CHECK(feria_holiday_count(fr, 2024, &count) == FERIA_OK && count == 11,
          "11 feries en France en 2024");

    char name[64];
    size_t len = 0;
    CHECK(feria_holiday_name(fr, 2024, 0, name, sizeof name, &len) == FERIA_OK,
          "nom du premier ferie");
    CHECK(strcmp(name, "Jour de l'an") == 0, "premier ferie = Jour de l'an");

    /* Securite : pointeurs nuls et pays inconnu. */
    CHECK(feria_is_holiday(NULL, 2024, 1, 1, &is_holiday) == FERIA_NULL_POINTER,
          "pointeur nul refuse");
    FeriaCalendar *bad = feria_calendar_new(99, &status);
    CHECK(bad == NULL && status == FERIA_UNKNOWN_COUNTRY, "pays inconnu refuse");

    feria_calendar_free(fr);
    feria_calendar_free(NULL); /* doit etre sans effet */

    if (failures == 0) {
        printf("feria-capi smoke: OK\n");
        return 0;
    }
    fprintf(stderr, "feria-capi smoke: %d echec(s)\n", failures);
    return 1;
}
