/* FANAL — animations et interactions du site (aucune dépendance). */
(() => {
  'use strict';

  const racine = document.documentElement;
  racine.classList.add('js');

  const mouvementReduit = window.matchMedia('(prefers-reduced-motion: reduce)');
  const calme = () => mouvementReduit.matches;

  /* ---------- En-tête : fond au défilement ---------- */

  const entete = document.getElementById('entete');
  const majEntete = () => {
    if (entete) entete.classList.toggle('est-defile', window.scrollY > 24);
  };
  majEntete();
  window.addEventListener('scroll', majEntete, { passive: true });

  /* ---------- Menu mobile ---------- */

  const burger = document.getElementById('burger');
  const nav = document.getElementById('nav');
  if (burger && nav) {
    const fermerMenu = (rendreFocus = false) => {
      const etaitOuvert = nav.classList.contains('est-ouvert');
      nav.classList.remove('est-ouvert');
      burger.setAttribute('aria-expanded', 'false');
      burger.setAttribute('aria-label', 'Ouvrir le menu');
      if (rendreFocus && etaitOuvert) burger.focus();
    };
    burger.addEventListener('click', () => {
      const ouvert = nav.classList.toggle('est-ouvert');
      burger.setAttribute('aria-expanded', String(ouvert));
      burger.setAttribute('aria-label', ouvert ? 'Fermer le menu' : 'Ouvrir le menu');
      if (ouvert) {
        // le menu est visible dès l'ouverture : le focus clavier entre dans le premier lien
        const premier = nav.querySelector('a[href]');
        if (premier) premier.focus();
      } else {
        burger.focus();
      }
    });
    nav.addEventListener('click', (e) => {
      if (e.target.closest('a')) fermerMenu(true);
    });
    document.addEventListener('keydown', (e) => {
      if (e.key === 'Escape') fermerMenu(nav.contains(document.activeElement));
    });
    window.addEventListener('resize', () => {
      if (window.innerWidth > 1060) fermerMenu(nav.contains(document.activeElement));
    });
  }

  /* ---------- Lien de section actif dans la navigation ---------- */

  const liensNav = [...document.querySelectorAll('.nav li > a[href^="#"]')];
  const sections = liensNav
    .map((a) => document.querySelector(a.getAttribute('href')))
    .filter(Boolean);
  if ('IntersectionObserver' in window && sections.length) {
    const observateurNav = new IntersectionObserver((entrees) => {
      for (const entree of entrees) {
        if (!entree.isIntersecting) continue;
        liensNav.forEach((a) => a.removeAttribute('aria-current'));
        const lien = liensNav.find((a) => a.getAttribute('href') === '#' + entree.target.id);
        if (lien) lien.setAttribute('aria-current', 'true');
      }
    }, { rootMargin: '-42% 0px -52% 0px' });
    sections.forEach((section) => observateurNav.observe(section));
  }

  /* ---------- Apparition au défilement ---------- */

  const aReveler = document.querySelectorAll('.reveler');
  if ('IntersectionObserver' in window && !calme()) {
    const observateur = new IntersectionObserver((entrees, obs) => {
      for (const entree of entrees) {
        if (!entree.isIntersecting) continue;
        entree.target.classList.add('est-visible');
        obs.unobserve(entree.target);
      }
    }, { threshold: 0.12, rootMargin: '0px 0px -6% 0px' });
    aReveler.forEach((el) => observateur.observe(el));
  } else {
    aReveler.forEach((el) => el.classList.add('est-visible'));
  }

  /* ---------- Parallaxe de l'accueil ---------- */

  const hero = document.getElementById('accueil');
  const imageHero = document.querySelector('.hero__image');
  let heroVisible = true;
  if (hero && 'IntersectionObserver' in window) {
    new IntersectionObserver(([entree]) => {
      heroVisible = entree.isIntersecting;
    }, { threshold: 0 }).observe(hero);
  }
  let parallaxeAttente = false;
  const majParallaxe = () => {
    parallaxeAttente = false;
    if (!imageHero || !hero || calme() || !heroVisible) return;
    const y = Math.min(window.scrollY, hero.offsetHeight);
    imageHero.style.transform = `translate3d(0, ${(y * 0.2).toFixed(1)}px, 0)`;
  };
  if (imageHero && hero) {
    window.addEventListener('scroll', () => {
      if (calme() || parallaxeAttente) return;
      parallaxeAttente = true;
      requestAnimationFrame(majParallaxe);
    }, { passive: true });
  }

  /* ---------- Compteurs de chiffres ---------- */

  const formateur = new Intl.NumberFormat('fr-FR');
  const compteurs = document.querySelectorAll('[data-compteur]');
  const animerCompteur = (el) => {
    const cible = Number(el.dataset.compteur);
    if (!Number.isFinite(cible)) return;
    const debut = performance.now();
    const duree = 1100;
    const pas = (maintenant) => {
      const t = Math.min(1, (maintenant - debut) / duree);
      const valeur = Math.round(cible * (1 - Math.pow(1 - t, 3)));
      el.textContent = formateur.format(valeur);
      if (t < 1) requestAnimationFrame(pas);
    };
    requestAnimationFrame(pas);
  };
  if (compteurs.length && 'IntersectionObserver' in window && !calme()) {
    const observateurCompteurs = new IntersectionObserver((entrees, obs) => {
      for (const entree of entrees) {
        if (!entree.isIntersecting) continue;
        obs.unobserve(entree.target);
        animerCompteur(entree.target);
      }
    }, { threshold: 0.5 });
    compteurs.forEach((el) => observateurCompteurs.observe(el));
  }

  /* ---------- Lanternes célestes de l'accueil (canvas) ---------- */

  const canvas = document.getElementById('lanternes');
  if (canvas && hero) {
    const ctx = canvas.getContext('2d');
    let largeur = 0;
    let hauteur = 0;
    let lanternes = [];
    let animation = 0;
    let enMarche = false;
    let derniere = 0;
    let heroVisibleCanvas = true;

    const creerSprite = (centre, milieu) => {
      const c = document.createElement('canvas');
      c.width = 64;
      c.height = 64;
      const g = c.getContext('2d');
      const degrade = g.createRadialGradient(32, 32, 0, 32, 32, 32);
      degrade.addColorStop(0, centre);
      degrade.addColorStop(0.3, milieu);
      degrade.addColorStop(1, 'rgba(0, 0, 0, 0)');
      g.fillStyle = degrade;
      g.fillRect(0, 0, 64, 64);
      return c;
    };
    const spriteChaud = creerSprite('rgba(255, 234, 186, 1)', 'rgba(255, 190, 96, .5)');
    const spriteAzur = creerSprite('rgba(200, 255, 245, 1)', 'rgba(99, 210, 192, .45)');

    const nouvelleLanterne = (auDepart) => {
      const azur = Math.random() < 0.16;
      return {
        x: Math.random() * largeur,
        y: auDepart ? Math.random() * hauteur : hauteur + 30 + Math.random() * 90,
        taille: (azur ? 12 : 18) + Math.random() * 28,
        vitesse: 7 + Math.random() * 16,
        amplitude: 8 + Math.random() * 22,
        phase: Math.random() * Math.PI * 2,
        derive: 0.14 + Math.random() * 0.32,
        eclat: 0.55 + Math.random() * 0.45,
        azur,
      };
    };

    const creerLanternes = () => {
      const nb = Math.round(Math.min(34, Math.max(12, (largeur * hauteur) / 38000)));
      lanternes = Array.from({ length: nb }, () => nouvelleLanterne(true));
    };

    const dessiner = (temps) => {
      if (!enMarche) return;
      const dt = Math.min(0.05, Math.max(0.001, (temps - derniere) / 1000));
      derniere = temps;
      ctx.clearRect(0, 0, largeur, hauteur);
      ctx.globalCompositeOperation = 'lighter';
      for (const l of lanternes) {
        l.y -= l.vitesse * dt;
        if (l.y < -70) Object.assign(l, nouvelleLanterne(false));
        const x = l.x + Math.sin((temps / 1000) * l.derive + l.phase) * l.amplitude;
        const opacite = Math.max(0.1, (0.5 + 0.32 * Math.sin(temps / 900 + l.phase)) * l.eclat);
        const t = l.taille;
        ctx.globalAlpha = opacite;
        ctx.drawImage(l.azur ? spriteAzur : spriteChaud, x - t / 2, l.y - t / 2, t, t);
        // petit cœur de pixel : la lanterne elle-même
        ctx.globalAlpha = Math.min(1, opacite * 1.15);
        ctx.fillStyle = l.azur ? '#c8fff4' : '#ffe6b0';
        const p = Math.max(2, Math.round(t * 0.07));
        ctx.fillRect(Math.round(x - p / 2), Math.round(l.y - p * 1.2), p, p * 2);
      }
      ctx.globalAlpha = 1;
      ctx.globalCompositeOperation = 'source-over';
      animation = requestAnimationFrame(dessiner);
    };

    const dimensionner = () => {
      const rect = canvas.getBoundingClientRect();
      const ratio = Math.min(2, window.devicePixelRatio || 1);
      largeur = Math.max(1, rect.width);
      hauteur = Math.max(1, rect.height);
      canvas.width = Math.round(largeur * ratio);
      canvas.height = Math.round(hauteur * ratio);
      ctx.setTransform(ratio, 0, 0, ratio, 0, 0);
      creerLanternes();
    };

    const demarrer = () => {
      if (enMarche || calme() || !heroVisibleCanvas || document.hidden) return;
      enMarche = true;
      derniere = performance.now();
      animation = requestAnimationFrame(dessiner);
    };
    const arreter = () => {
      enMarche = false;
      cancelAnimationFrame(animation);
    };

    dimensionner();
    demarrer();

    let minuterieRedimension = 0;
    window.addEventListener('resize', () => {
      clearTimeout(minuterieRedimension);
      minuterieRedimension = setTimeout(() => {
        arreter();
        dimensionner();
        demarrer();
      }, 180);
    });
    if ('IntersectionObserver' in window) {
      new IntersectionObserver(([entree]) => {
        heroVisibleCanvas = entree.isIntersecting;
        if (heroVisibleCanvas) demarrer(); else arreter();
      }, { threshold: 0.02 }).observe(hero);
    }
    document.addEventListener('visibilitychange', () => {
      if (document.hidden) arreter(); else demarrer();
    });
    mouvementReduit.addEventListener('change', () => {
      if (calme()) arreter(); else demarrer();
    });
  }

  /* ---------- La lanterne qui éclaire la scène « lumière » ---------- */

  const scene = document.querySelector('[data-lanterne]');
  const sceneCadre = scene ? scene.closest('.scene__cadre') : null;
  if (scene && sceneCadre) {
    let lx = 0.5;
    let ly = 0.5;
    let cx = 0.5;
    let cy = 0.5;
    let derniereAction = -Infinity;
    let sceneVisible = false;
    let animationScene = 0;

    const appliquer = () => {
      scene.style.setProperty('--lx', (lx * 100).toFixed(2) + '%');
      scene.style.setProperty('--ly', (ly * 100).toFixed(2) + '%');
    };
    const boucle = (temps) => {
      if (calme() || !sceneVisible) {
        animationScene = 0;
        return;
      }
      const secondes = temps / 1000;
      if (temps - derniereAction > 2600) {
        // dérive lente en huit : la lanterne explore la scène seule
        cx = 0.5 + Math.cos(secondes * 0.32) * 0.3;
        cy = 0.48 + Math.sin(secondes * 0.5) * 0.22;
      }
      lx += (cx - lx) * 0.075;
      ly += (cy - ly) * 0.075;
      appliquer();
      animationScene = requestAnimationFrame(boucle);
    };
    const demarrerScene = () => {
      if (calme() || animationScene) return;
      animationScene = requestAnimationFrame(boucle);
    };
    const arreterScene = () => {
      cancelAnimationFrame(animationScene);
      animationScene = 0;
    };

    scene.addEventListener('pointermove', (e) => {
      const rect = scene.getBoundingClientRect();
      cx = Math.min(1, Math.max(0, (e.clientX - rect.left) / rect.width));
      cy = Math.min(1, Math.max(0, (e.clientY - rect.top) / rect.height));
      derniereAction = performance.now();
      sceneCadre.classList.add('est-active');
      if (calme()) {
        lx = cx;
        ly = cy;
        appliquer();
      } else {
        demarrerScene();
      }
    });
    scene.addEventListener('pointerleave', () => {
      derniereAction = Math.min(derniereAction, performance.now() - 2000);
    });

    if (calme()) {
      appliquer();
    } else if ('IntersectionObserver' in window) {
      new IntersectionObserver(([entree]) => {
        sceneVisible = entree.isIntersecting;
        if (sceneVisible) demarrerScene(); else arreterScene();
      }, { threshold: 0.12 }).observe(scene);
    } else {
      sceneVisible = true;
      demarrerScene();
    }
    mouvementReduit.addEventListener('change', () => {
      if (calme()) {
        arreterScene();
        lx = cx = 0.5;
        ly = cy = 0.5;
        appliquer();
      } else {
        demarrerScene();
      }
    });
  }

  /* ---------- Galerie et visionneuse ---------- */

  const vignettes = [...document.querySelectorAll('.vignette[data-image]')];
  const visionneuse = document.getElementById('visionneuse');
  if (vignettes.length && visionneuse && typeof visionneuse.showModal === 'function') {
    const image = visionneuse.querySelector('[data-visionneuse-image]');
    const legende = visionneuse.querySelector('[data-visionneuse-legende]');
    const compteur = visionneuse.querySelector('[data-visionneuse-compteur]');
    let index = 0;

    const afficher = (i) => {
      index = (i + vignettes.length) % vignettes.length;
      const vignette = vignettes[index];
      const vignetteImage = vignette.querySelector('img');
      image.src = vignette.dataset.image;
      image.alt = vignetteImage ? vignetteImage.alt : '';
      legende.textContent = vignette.dataset.legende || '';
      compteur.textContent = `${index + 1} / ${vignettes.length}`;
      [index + 1, index - 1].forEach((k) => {
        const voisine = vignettes[(k + vignettes.length) % vignettes.length];
        if (voisine) {
          const precharge = new Image();
          precharge.src = voisine.dataset.image;
        }
      });
    };
    const ouvrir = (i) => {
      afficher(i);
      visionneuse.showModal();
      document.body.classList.add('visionneuse-ouverte');
    };
    const fermer = () => visionneuse.close();

    vignettes.forEach((vignette, i) => vignette.addEventListener('click', () => ouvrir(i)));
    visionneuse.querySelector('[data-visionneuse-fermer]').addEventListener('click', fermer);
    visionneuse.querySelector('[data-visionneuse-prec]').addEventListener('click', () => afficher(index - 1));
    visionneuse.querySelector('[data-visionneuse-suiv]').addEventListener('click', () => afficher(index + 1));
    visionneuse.addEventListener('click', (e) => {
      if (e.target === visionneuse) fermer();
    });
    visionneuse.addEventListener('close', () => {
      document.body.classList.remove('visionneuse-ouverte');
    });
    visionneuse.addEventListener('keydown', (e) => {
      if (e.key === 'ArrowLeft') {
        e.preventDefault();
        afficher(index - 1);
      } else if (e.key === 'ArrowRight') {
        e.preventDefault();
        afficher(index + 1);
      }
    });
  }

  /* ---------- Dernière version publiée (GitHub Releases) ---------- */

  const DEPOT = 'RudyOfficiel/Fanal-Voxel';
  // seules les adresses GitHub de ce dépôt, sur le chemin officiel des releases, sont acceptées
  const LIEN_RELEASE = new RegExp(
    `^https://github\\.com/${DEPOT}/releases/download/[A-Za-z0-9._-]+/(Fanal-Launcher-Windows\\.exe|Fanal-Windows\\.exe)$`
  );
  const lienRelease = (url, fichier) =>
    typeof url === 'string' && LIEN_RELEASE.test(url) && url.endsWith('/' + fichier);
  const tagValide = (tag) => typeof tag === 'string' && /^[A-Za-z0-9._-]{1,32}$/.test(tag);
  const chercherDerniereVersion = async () => {
    try {
      const reponse = await fetch(`https://api.github.com/repos/${DEPOT}/releases/latest`, {
        headers: { Accept: 'application/vnd.github+json' },
        cache: 'no-store',
      });
      if (!reponse.ok) return;
      const release = await reponse.json();
      const tag = tagValide(release.tag_name) ? release.tag_name : '';
      const actifs = Array.isArray(release.assets) ? release.assets : [];
      const launcher = actifs.find((a) => a.name === 'Fanal-Launcher-Windows.exe');
      const jeu = actifs.find((a) => a.name === 'Fanal-Windows.exe');
      // Si l'API répond, on pointe directement sur les fichiers de cette release,
      // après avoir vérifié l'hôte et le nom du fichier.
      if (launcher && lienRelease(launcher.browser_download_url, 'Fanal-Launcher-Windows.exe')) {
        document.querySelectorAll('[data-lien-launcher]').forEach((a) => {
          a.href = launcher.browser_download_url;
        });
      }
      if (jeu && lienRelease(jeu.browser_download_url, 'Fanal-Windows.exe')) {
        document.querySelectorAll('[data-lien-jeu]').forEach((a) => {
          a.href = jeu.browser_download_url;
        });
      }
      if (tag) {
        const date = release.published_at ? new Date(release.published_at) : null;
        const dateLisible = date && !Number.isNaN(date.getTime())
          ? date.toLocaleDateString('fr-FR', { day: 'numeric', month: 'long', year: 'numeric', timeZone: 'UTC' })
          : '';
        const texte = dateLisible
          ? `Version ${tag}, publiée le ${dateLisible}`
          : `Version ${tag} disponible`;
        document.querySelectorAll('[data-version-launcher]').forEach((el) => {
          el.textContent = texte;
        });
      }
    } catch (erreur) {
      // Hors ligne ou API limitée : les liens « releases/latest/download » restent valides.
    }
  };
  chercherDerniereVersion();
})();
